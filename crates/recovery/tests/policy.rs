//! 恢复策略的行为测试。
#![allow(clippy::unwrap_used)]

use cac_domain::{
    FailureCategory, Goal, GoalStatus, ResumeMode, SessionId, SessionSnapshot, SessionSummary,
    Settings, Turn, TurnOutcome, UsageSnapshot, UsageWindow,
};
use cac_recovery::{
    Assessment, assess, choose_mode, next_quota_check, quota_is_ready, retry_delay,
};
use chrono::{DateTime, TimeDelta, Utc};

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000 + seconds, 0).unwrap()
}

fn snapshot(outcome: TurnOutcome, goal: Option<(GoalStatus, i64)>) -> SessionSnapshot {
    SessionSnapshot {
        summary: SessionSummary {
            id: SessionId::new("s1"),
            title: "测试".into(),
            cwd: "/tmp".into(),
            origin: "test".into(),
            updated_at: at(100),
        },
        last_turn: Some(Turn { id: "t1".into(), outcome, started_at: Some(at(50)) }),
        goal: goal.map(|(status, updated)| Goal {
            objective: "目标".into(),
            status,
            updated_at: at(updated),
        }),
    }
}

fn usage(allowed: Option<bool>, resets: &[(i32, i64)]) -> UsageSnapshot {
    UsageSnapshot {
        allowed,
        windows: resets
            .iter()
            .map(|(used, reset)| UsageWindow {
                used_percent: *used,
                duration_minutes: Some(300),
                resets_at: Some(at(*reset)),
            })
            .collect(),
        plan: None,
        fetched_at: at(0),
    }
}

const QUOTA: TurnOutcome = TurnOutcome::Failed(FailureCategory::QuotaExhausted);

#[test]
fn user_interruption_is_never_a_failure() {
    let result = assess(&snapshot(TurnOutcome::Interrupted, None));
    assert_eq!(result, Assessment::Interrupted);
}

#[test]
fn completed_turn_with_usage_limited_goal_counts_as_quota_failure() {
    let limited = snapshot(TurnOutcome::Completed, Some((GoalStatus::UsageLimited, 60)));
    assert_eq!(assess(&limited), Assessment::Failed(FailureCategory::QuotaExhausted));
    let done = snapshot(TurnOutcome::Completed, Some((GoalStatus::Complete, 60)));
    assert_eq!(assess(&done), Assessment::Healthy);
}

#[test]
fn usage_limited_goal_is_resumed_natively() {
    let mode = choose_mode(&snapshot(QUOTA, Some((GoalStatus::UsageLimited, 60))));
    assert_eq!(mode, ResumeMode::NativeGoal { previous: GoalStatus::UsageLimited });
}

#[test]
fn deliberately_stopped_goals_are_left_alone() {
    for status in [GoalStatus::Paused, GoalStatus::Complete, GoalStatus::BudgetLimited] {
        assert_eq!(choose_mode(&snapshot(QUOTA, Some((status, 60)))), ResumeMode::Message);
    }
}

#[test]
fn blocked_goal_is_resumed_only_when_the_failed_turn_blocked_it() {
    let failed = TurnOutcome::Failed(FailureCategory::Network);
    let by_turn = choose_mode(&snapshot(failed, Some((GoalStatus::Blocked, 60))));
    assert_eq!(by_turn, ResumeMode::NativeGoal { previous: GoalStatus::Blocked });
    let earlier = choose_mode(&snapshot(failed, Some((GoalStatus::Blocked, 10))));
    assert_eq!(earlier, ResumeMode::Message);
}

#[test]
fn server_verdict_overrides_reset_times() {
    // 重置时间已过，但服务端仍不允许：必须继续等待。
    assert!(!quota_is_ready(&usage(Some(false), &[(100, 10)]), at(20)));
    // 重置时间未到，但用户提前重置了额度：可以恢复。
    assert!(quota_is_ready(&usage(Some(true), &[(100, 900)]), at(20)));
}

#[test]
fn falls_back_to_windows_without_server_verdict() {
    assert!(!quota_is_ready(&usage(None, &[(100, 10), (100, 900)]), at(20)));
    assert!(quota_is_ready(&usage(None, &[(100, 10), (48, 900)]), at(20)));
}

#[test]
fn quota_check_waits_for_reset_but_keeps_polling() {
    let settings = Settings::default();
    let soon = next_quota_check(Some(&usage(Some(false), &[(100, 60)])), &settings, at(0));
    assert_eq!(soon, at(90));
    let far = next_quota_check(Some(&usage(Some(false), &[(100, 9_000)])), &settings, at(0));
    assert_eq!(far, at(300));
    assert_eq!(next_quota_check(None, &settings, at(0)), at(300));
}

#[test]
fn retry_delay_grows_and_stays_bounded() {
    let settings = Settings::default();
    let delays: Vec<_> = (0..40).map(|n| retry_delay(n, "s1", &settings).as_secs()).collect();
    assert!((30..=36).contains(&delays[0]));
    assert!(delays[3] > delays[0]);
    let limit = TimeDelta::seconds(1800 + 360).num_seconds() as u64;
    assert!(delays.iter().all(|delay| *delay <= limit));
}
