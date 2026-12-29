//! 使用真实的 Codex 验证检测与恢复。各测试互相独立，可以并行运行。
#![allow(clippy::unwrap_used)]

use cac_domain::{
    AgentClient, FailureCategory, GoalStatus, ResumeChannel, ResumeMode, ResumeProgress, SessionId,
    TurnOutcome,
};
use cac_integration_tests::{Behavior, Lab};

const NATIVE: ResumeMode = ResumeMode::NativeGoal { previous: GoalStatus::UsageLimited };

macro_rules! lab {
    () => {
        match Lab::new().await {
            Some(lab) => lab,
            None => return,
        }
    };
}

#[tokio::test]
async fn detects_quota_and_server_failures_from_structured_codes() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    assert_eq!(host.run_turn(&id, "x").await, "failed");
    let outcome = lab.inspect(&id).await.last_turn.unwrap().outcome;
    assert_eq!(outcome, TurnOutcome::Failed(FailureCategory::QuotaExhausted));

    lab.model.behave(Behavior::ServerError);
    assert_eq!(host.run_turn(&id, "x").await, "failed");
    let outcome = lab.inspect(&id).await.last_turn.unwrap().outcome;
    assert_eq!(outcome, TurnOutcome::Failed(FailureCategory::ServerError));

    let sessions = lab.client.list_sessions().await.unwrap();
    assert!(sessions.iter().any(|session| session.id.as_str() == id));
}

#[tokio::test]
async fn idle_session_is_continued_by_a_message() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    host.run_turn(&id, "x").await;
    host.close().await;

    lab.model.behave(Behavior::Answer);
    let before = lab.model.request_count();
    let receipt = lab.resume(&id, ResumeMode::Message).await;
    assert_eq!(receipt.channel, ResumeChannel::Owned);
    lab.wait_progress(&id, &receipt, ResumeProgress::Settled).await;
    assert_eq!(lab.inspect(&id).await.last_turn.unwrap().outcome, TurnOutcome::Completed);
    assert!(lab.model.saw_text(before, "CONTINUE-MARKER"));

    // 执行结束后会话必须立即释放，用户才能重新打开。
    lab.host().await.open_session(&id).await;
    lab.client.shutdown().await;
}

#[tokio::test]
async fn idle_goal_runs_many_turns_without_any_message() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    assert_eq!(host.set_goal(&id, "finish the work").await, "failed");
    host.close().await;
    assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::UsageLimited);

    lab.model.behave(Behavior::Answer);
    let before = lab.model.request_count();
    let receipt = lab.resume(&id, NATIVE).await;
    assert_eq!(receipt.channel, ResumeChannel::Owned);
    // 只激活一次目标，却连续执行多轮，说明恢复的是自主执行状态。
    lab.wait_requests(before + 3).await;
    assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::Active);
    assert!(!lab.model.saw_text(before, "CONTINUE-MARKER"));

    // 再次耗尽额度时，执行应当停下并如实反映状态，等待下一个周期。
    lab.model.behave(Behavior::UsageLimit);
    lab.wait_progress(&id, &receipt, ResumeProgress::Settled).await;
    assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::UsageLimited);
    lab.client.shutdown().await;
}

#[tokio::test]
async fn open_session_is_continued_by_the_process_that_owns_it() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    host.run_turn(&id, "x").await;

    lab.model.behave(Behavior::Answer);
    let receipt = lab.resume(&id, ResumeMode::Message).await;
    assert_eq!(receipt.channel, ResumeChannel::HandedOff);
    assert_eq!(host.wait_turn(&id).await, "completed");
    lab.wait_progress(&id, &receipt, ResumeProgress::Settled).await;
}

#[tokio::test]
async fn open_goal_resumes_its_autonomous_loop_in_the_owner() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    host.set_goal(&id, "finish the work").await;

    lab.model.behave(Behavior::Answer);
    let before = lab.model.request_count();
    let receipt = lab.resume(&id, NATIVE).await;
    assert_eq!(receipt.channel, ResumeChannel::HandedOff);
    // 一条唤醒消息之后，持有者自行开始后续各轮。
    for _ in 0..3 {
        assert_eq!(host.wait_turn(&id).await, "completed");
    }
    assert!(lab.model.request_count() >= before + 3);
    lab.wait_progress(&id, &receipt, ResumeProgress::Running).await;
}

#[tokio::test]
async fn withdrawing_restores_the_goal_and_empties_the_queue() {
    let lab = lab!();
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::UsageLimit);
    host.set_goal(&id, "finish the work").await;

    let before = lab.model.request_count();
    let receipt = lab.resume(&id, NATIVE).await;
    // 对方约 10 秒检查一次队列，此时通常还没有取走；若已取走则应如实返回 false。
    let withdrawn = lab.client.withdraw(&SessionId::new(&id), &receipt).await.unwrap();
    if withdrawn {
        assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::UsageLimited);
        assert_eq!(lab.model.request_count(), before);
    }
}

#[tokio::test]
async fn ephemeral_message_uses_the_model_but_leaves_no_session() {
    let lab = lab!();
    lab.model.behave(Behavior::Answer);
    let before = lab.model.request_count();
    lab.client.send_ephemeral("KEEP-MARKER", None).await.unwrap();
    assert!(lab.model.saw_text(before, "KEEP-MARKER"));
    assert!(lab.client.list_sessions().await.unwrap().is_empty());

    // 选择的模型必须真正用于请求，而不只是被接受。
    let models = lab.client.models().await.unwrap();
    let chosen = models.last().unwrap().id.clone();
    let before = lab.model.request_count();
    lab.client.send_ephemeral("KEEP-MARKER", Some(&chosen)).await.unwrap();
    assert!(lab.model.saw_text(before, &format!("\"model\":\"{chosen}\"")));

    lab.model.behave(Behavior::UsageLimit);
    assert!(lab.client.send_ephemeral("KEEP-MARKER", None).await.is_err());
    lab.client.shutdown().await;
}

#[tokio::test]
async fn lists_every_session_across_pages() {
    let lab = lab!();
    lab.model.behave(Behavior::Answer);
    let mut host = lab.host().await;
    for _ in 0..105 {
        host.new_session(&lab.workspace).await;
    }
    assert_eq!(lab.client.list_sessions().await.unwrap().len(), 105);
    lab.client.shutdown().await;
}
