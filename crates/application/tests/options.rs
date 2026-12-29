//! 可选行为的测试：时间段、额度保留、保持窗口、通知、防止睡眠与切换账号。
#![allow(clippy::unwrap_used, clippy::panic)]

mod support;

use cac_domain::{
    FailureCategory, GoalStatus, Hold, NoticeKind, ResumeProgress, SessionId, Settings, TaskState,
    TurnOutcome,
};
use chrono::TimeDelta;
use support::{Lab, session, start, with_goal};

const QUOTA: TurnOutcome = TurnOutcome::Failed(FailureCategory::QuotaExhausted);
const NETWORK: TurnOutcome = TurnOutcome::Failed(FailureCategory::Network);

async fn watching(outcome: TurnOutcome, settings: Settings) -> Lab {
    let lab = Lab::new(vec![session("a", "t1", outcome)], settings).await;
    lab.engine.watch(&SessionId::new("a")).await.unwrap();
    lab.world(|world| world.allowed = Some(true));
    lab
}

fn resumed(lab: &Lab) -> usize {
    lab.world(|world| world.resumed.len())
}

#[tokio::test]
async fn resumes_only_within_the_active_hours() {
    // 测试的起始时间是 08:00。
    assert_eq!(start().format("%H:%M").to_string(), "08:00");
    let active_hours = Some("09:00-10:00".parse().unwrap());
    let lab = watching(NETWORK, Settings { active_hours, ..Settings::default() }).await;
    lab.advance(0).await;
    lab.advance(600).await;
    assert_eq!(resumed(&lab), 0);
    assert_eq!(lab.engine.status().await.hold, Some(Hold::OutsideHours));

    lab.advance(3000).await;
    assert_eq!(resumed(&lab), 1);
    assert_eq!(lab.engine.status().await.hold, None);
}

#[tokio::test]
async fn keeps_the_reserved_quota_unless_the_user_insists() {
    let lab = watching(NETWORK, Settings { reserve_percent: 20, ..Settings::default() }).await;
    lab.world(|world| world.used_percent = 85);
    lab.advance(0).await;
    lab.advance(600).await;
    assert_eq!(resumed(&lab), 0);
    assert_eq!(lab.engine.status().await.hold, Some(Hold::QuotaReserve));

    lab.engine.recover_now(&SessionId::new("a")).await.unwrap();
    lab.advance(1).await;
    assert_eq!(resumed(&lab), 1);
}

/// 尚未开始的窗口：没有用量，重置时间总是此刻加上窗口长度。
fn idle_window(lab: &Lab, minutes_later: i64) {
    let now = start() + TimeDelta::minutes(minutes_later);
    lab.world(|world| {
        world.used_percent = 0;
        world.fetched_at = now;
        world.resets_at = now + TimeDelta::minutes(300);
    });
}

#[tokio::test]
async fn starts_idle_windows_without_repeating_too_often() {
    let settings = Settings { keep_windows_open: true, ..Settings::default() };
    let lab = Lab::new(vec![session("a", "t1", TurnOutcome::Completed)], settings).await;
    lab.world(|world| world.allowed = Some(true));
    idle_window(&lab, 0);
    lab.advance(0).await;
    lab.advance(60).await;
    assert_eq!(lab.world(|world| world.ephemeral.len()), 1);

    // 窗口已经开始：重置时间不再后移，即使用量仍显示为 0 也不发送。
    lab.world(|world| world.fetched_at = start() + TimeDelta::minutes(30));
    lab.advance(1800).await;
    assert_eq!(lab.world(|world| world.ephemeral.len()), 1);

    idle_window(&lab, 310);
    lab.advance(16_800).await;
    assert_eq!(lab.world(|world| world.ephemeral.len()), 2);
}

#[tokio::test]
async fn sends_to_the_chosen_session_only_while_it_is_idle() {
    let settings = Settings {
        keep_windows_open: true,
        keep_windows_session: Some(SessionId::new("a")),
        ..Settings::default()
    };
    let idle = session("a", "t1", TurnOutcome::Completed);
    let cases = [
        (idle.clone(), 1),
        (session("a", "t1", QUOTA), 0),
        (session("a", "t1", TurnOutcome::InProgress), 0),
        (with_goal(idle, GoalStatus::Active), 0),
        (session("other", "t1", TurnOutcome::Completed), 0),
    ];
    for (snapshot, expected) in cases {
        let lab = Lab::new(vec![snapshot], settings.clone()).await;
        lab.world(|world| world.allowed = Some(true));
        idle_window(&lab, 0);
        lab.advance(0).await;
        assert_eq!(
            (resumed(&lab), lab.world(|world| world.ephemeral.len())),
            (expected, 1 - expected)
        );
    }
}

#[tokio::test]
async fn keeps_windows_with_the_chosen_hours_model_and_message() {
    // 测试的起始时间是 08:00。模型不可用时改用默认模型，而不是一直失败。
    for (model, used) in [("small", Some("small")), ("gone", None)] {
        let settings = Settings {
            keep_windows_open: true,
            keep_windows_hours: Some("09:00-18:00".parse().unwrap()),
            keep_windows_model: Some(model.into()),
            keep_windows_message: "hi".into(),
            ..Settings::default()
        };
        let lab = Lab::new(vec![session("a", "t1", TurnOutcome::Completed)], settings).await;
        lab.world(|world| world.allowed = Some(true));
        idle_window(&lab, 0);
        lab.advance(0).await;
        assert!(lab.world(|world| world.ephemeral.is_empty()));

        idle_window(&lab, 60);
        lab.advance(3600).await;
        let sent = lab.world(|world| world.ephemeral.clone());
        assert_eq!(sent, [("hi".to_owned(), used.map(str::to_owned))]);
    }
}

#[tokio::test]
async fn notifies_about_results_and_stays_awake_while_waiting() {
    let lab = watching(NETWORK, Settings { keep_awake: true, ..Settings::default() }).await;
    lab.advance(0).await;
    assert!(lab.world(|world| world.awake && world.notices.is_empty()));

    lab.advance(600).await;
    lab.world(|world| {
        world.progress = ResumeProgress::Settled;
        world.sessions[0] = session("a", "t2", TurnOutcome::Completed);
    });
    lab.advance(1).await;
    let notices = lab.world(|world| world.notices.clone());
    assert_eq!(notices.len(), 1);
    assert_eq!((notices[0].kind, notices[0].project.as_str()), (NoticeKind::Recovered, "tmp"));
    assert!(!lab.world(|world| world.awake));
    let stats = lab.engine.stats().await.unwrap();
    assert_eq!((stats.recovered, stats.unresolved), (1, 0));
}

#[tokio::test]
async fn checks_the_quota_again_right_after_switching_accounts() {
    let lab = watching(QUOTA, Settings::default()).await;
    lab.world(|world| {
        world.allowed = Some(false);
        // 缓存在正常情况下仍然有效。
        world.fetched_at = start();
    });
    lab.advance(0).await;
    assert_eq!(lab.task("a").await.state, TaskState::WaitingQuota);

    lab.world(|world| world.allowed = Some(true));
    lab.advance(1).await;
    assert_eq!(resumed(&lab), 0);

    lab.world(|world| world.account = 2);
    lab.advance(1).await;
    assert_eq!(resumed(&lab), 1);
    assert_eq!(lab.engine.status().await.usage.unwrap().allowed, Some(true));
}
