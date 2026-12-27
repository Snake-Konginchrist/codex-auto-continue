//! 选择恢复方式：恢复原生 Goal，还是发送普通消息。

use cac_domain::{Goal, GoalStatus, ResumeMode, SessionSnapshot, Turn, TurnOutcome};

/// 为已确认中断的会话选择恢复方式。
///
/// 只有因错误而停下的 Goal 才会被重新激活。用户主动暂停、已经完成、
/// 预算用尽或被模型判定为受阻的 Goal 都保持原样，此时只续跑被中断的那一轮。
pub fn choose_mode(snapshot: &SessionSnapshot) -> ResumeMode {
    match &snapshot.goal {
        Some(goal) if stopped_by_failure(goal, snapshot.last_turn.as_ref()) => {
            ResumeMode::NativeGoal { previous: goal.status }
        }
        _ => ResumeMode::Message,
    }
}

fn stopped_by_failure(goal: &Goal, last_turn: Option<&Turn>) -> bool {
    match goal.status {
        GoalStatus::UsageLimited => true,
        // 目标仍处于激活状态却没有执行，说明承载它的进程已经退出。
        GoalStatus::Active => true,
        GoalStatus::Blocked => last_turn.is_some_and(|turn| blocked_by_turn(goal, turn)),
        GoalStatus::Paused | GoalStatus::BudgetLimited | GoalStatus::Complete => false,
    }
}

/// 区分“因执行出错而受阻”与“模型认为目标无法推进而受阻”。
///
/// 两者的状态同为 Blocked。前者由失败的那一轮写入，更新时间必然不早于该轮开始；
/// 若目标更早就已受阻，说明与这次失败无关，不应擅自激活。
fn blocked_by_turn(goal: &Goal, turn: &Turn) -> bool {
    matches!(turn.outcome, TurnOutcome::Failed(_))
        && turn.started_at.is_some_and(|started| goal.updated_at >= started)
}
