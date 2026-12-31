//! 引擎的端到端行为测试，外部客户端由假实现代替。
#![allow(clippy::unwrap_used, clippy::panic)]

mod support;

use cac_application::EngineError;
use cac_domain::{
    FailureCategory, GoalStatus, ResumeChannel, ResumeMode, ResumeProgress, SessionId, Settings,
    TaskState, TurnOutcome,
};
use support::{Lab, session, with_goal};

const QUOTA: TurnOutcome = TurnOutcome::Failed(FailureCategory::QuotaExhausted);
const NETWORK: TurnOutcome = TurnOutcome::Failed(FailureCategory::Network);

async fn watched(sessions: Vec<cac_domain::SessionSnapshot>) -> Lab {
    let ids: Vec<_> = sessions.iter().map(|session| session.summary.id.clone()).collect();
    let lab = Lab::new(sessions, Settings::default()).await;
    for id in ids {
        lab.engine.watch(&id).await.unwrap();
    }
    lab
}

#[tokio::test]
async fn waits_for_quota_then_resumes_and_recovers() {
    let lab = watched(vec![session("a", "t1", QUOTA)]).await;
    lab.advance(0).await;
    assert_eq!(lab.task("a").await.state, TaskState::WaitingQuota);

    // 重置时间已过，但服务端仍未放行，不得恢复。
    lab.advance(4000).await;
    assert!(lab.world(|world| world.resumed.is_empty()));

    lab.world(|world| world.allowed = Some(true));
    lab.advance(400).await;
    let requests = lab.world(|world| world.resumed.clone());
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].mode, ResumeMode::Message);

    lab.advance(1).await;
    assert_eq!(lab.task("a").await.state, TaskState::Running);
    lab.world(|world| {
        world.progress = ResumeProgress::Settled;
        world.sessions[0] = session("a", "t2", TurnOutcome::Completed);
    });
    lab.advance(1).await;
    let task = lab.task("a").await;
    assert_eq!((task.state, task.recovered_count, task.attempts), (TaskState::Watching, 1, 0));
}

#[tokio::test]
async fn usage_limited_goal_uses_native_recovery() {
    let lab = watched(vec![with_goal(session("a", "t1", QUOTA), GoalStatus::UsageLimited)]).await;
    lab.world(|world| world.allowed = Some(true));
    lab.advance(0).await;
    lab.advance(60).await;
    let mode = lab.world(|world| world.resumed[0].mode.clone());
    assert_eq!(mode, ResumeMode::NativeGoal { previous: GoalStatus::UsageLimited });
}

#[tokio::test]
async fn long_tasks_survive_many_quota_cycles() {
    let lab = watched(vec![session("a", "t0", QUOTA)]).await;
    lab.advance(0).await;
    for cycle in 1..=12 {
        lab.world(|world| world.allowed = Some(true));
        lab.advance(400).await;
        assert_eq!(lab.world(|world| world.resumed.len()), cycle);
        lab.world(|world| {
            world.allowed = Some(false);
            world.progress = ResumeProgress::Settled;
            world.sessions[0] = session("a", &format!("t{cycle}"), QUOTA);
        });
        lab.advance(600).await;
        assert_eq!(lab.task("a").await.state, TaskState::WaitingQuota, "第 {cycle} 个周期");
    }
}

#[tokio::test]
async fn never_resumes_after_user_interruption_or_unrecoverable_errors() {
    let blocked = TurnOutcome::Failed(FailureCategory::PolicyBlocked);
    let lab = watched(vec![
        session("stopped", "t1", TurnOutcome::Interrupted),
        session("blocked", "t1", blocked),
    ])
    .await;
    lab.world(|world| world.allowed = Some(true));
    for _ in 0..5 {
        lab.advance(4000).await;
    }
    assert_eq!(lab.task("stopped").await.state, TaskState::Watching);
    assert_eq!(lab.task("blocked").await.state, TaskState::NeedsAttention);
    assert!(lab.world(|world| world.resumed.is_empty()));
}

#[tokio::test]
async fn cancels_when_the_user_already_continued() {
    let lab = watched(vec![session("a", "t1", QUOTA)]).await;
    lab.advance(0).await;
    lab.world(|world| {
        world.allowed = Some(true);
        world.sessions[0] = session("a", "t2", TurnOutcome::InProgress);
    });
    lab.advance(400).await;
    assert_eq!(lab.task("a").await.state, TaskState::Watching);
    assert!(lab.world(|world| world.resumed.is_empty()));
}

#[tokio::test]
async fn respects_the_concurrency_limit() {
    let sessions = ["a", "b", "c"].map(|id| session(id, "t1", NETWORK)).to_vec();
    let lab = watched(sessions).await;
    lab.world(|world| world.allowed = Some(true));
    lab.advance(0).await;
    lab.advance(60).await;
    assert_eq!(lab.world(|world| world.resumed.len()), 2);
    lab.advance(60).await;
    assert_eq!(lab.world(|world| world.resumed.len()), 2);
}

#[tokio::test]
async fn gives_up_after_the_attempt_limit() {
    let lab = watched(vec![session("a", "t1", NETWORK)]).await;
    lab.world(|world| {
        world.allowed = Some(true);
        world.resume_fails = true;
    });
    for _ in 0..12 {
        lab.advance(4000).await;
    }
    let task = lab.task("a").await;
    assert_eq!((task.state, task.attempts), (TaskState::NeedsAttention, 8));
    assert!(task.last_error.is_some());
}

#[tokio::test]
async fn withdraws_requests_nobody_picks_up() {
    let lab = watched(vec![session("a", "t1", NETWORK)]).await;
    lab.world(|world| {
        world.allowed = Some(true);
        world.channel = ResumeChannel::HandedOff;
        world.progress = ResumeProgress::Pending;
    });
    lab.advance(0).await;
    lab.advance(60).await;
    lab.advance(10).await;
    assert_eq!(lab.world(|world| world.withdrawn), 0);
    lab.advance(300).await;
    assert_eq!(lab.world(|world| world.withdrawn), 1);
    assert_eq!(lab.task("a").await.state, TaskState::WaitingRetry);
}

#[tokio::test]
async fn continues_work_cut_short_by_its_own_restart() {
    let lab = watched(vec![session("a", "t1", NETWORK)]).await;
    lab.world(|world| world.allowed = Some(true));
    lab.advance(0).await;
    lab.advance(60).await;
    lab.world(|world| {
        world.progress = ResumeProgress::Lost;
        world.sessions[0] = session("a", "t2", TurnOutcome::Interrupted);
    });
    lab.advance(1).await;
    let task = lab.task("a").await;
    assert_eq!(task.failure, Some(FailureCategory::HostTerminated));
    assert_eq!(task.state, TaskState::WaitingRetry);
}

#[tokio::test]
async fn auto_enroll_only_picks_recoverable_sessions() {
    let settings = Settings { auto_enroll: true, ..Settings::default() };
    let sessions = vec![
        session("limit", "t1", QUOTA),
        session("done", "t1", TurnOutcome::Completed),
        session("login", "t1", TurnOutcome::Failed(FailureCategory::Authentication)),
    ];
    let lab = Lab::new(sessions, settings).await;
    lab.advance(0).await;
    let tasks = lab.engine.tasks().await.unwrap();
    let ids: Vec<_> = tasks.iter().map(|task| task.session_id.as_str()).collect();
    assert_eq!(ids, vec!["limit"]);
}

#[tokio::test]
async fn auto_enroll_ignores_long_abandoned_sessions() {
    let settings = Settings { auto_enroll: true, ..Settings::default() };
    let lab = Lab::new(vec![session("old", "t1", QUOTA)], settings).await;
    lab.advance(8 * 24 * 3600).await;
    assert!(lab.engine.tasks().await.unwrap().is_empty());
}

#[tokio::test]
async fn recover_now_requires_an_interrupted_session() {
    let lab = Lab::new(vec![session("a", "t1", TurnOutcome::Completed)], Settings::default()).await;
    let result = lab.engine.recover_now(&SessionId::new("a")).await;
    assert!(matches!(result, Err(EngineError::NotInterrupted(_))));
    // 被拒绝的会话不能因此留在监视列表中。
    assert!(lab.engine.tasks().await.unwrap().is_empty());
}
