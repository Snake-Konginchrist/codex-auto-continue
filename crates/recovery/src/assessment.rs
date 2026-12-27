//! 判断会话当前是否因可恢复的原因中断。

use cac_domain::{FailureCategory, GoalStatus, SessionSnapshot, TurnOutcome};

/// 对会话状态的判断结论。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Assessment {
    /// 没有因错误中断，包括正常完成、空会话。
    Healthy,
    /// 正在执行。
    InProgress,
    /// 最后一轮被打断。可能是用户主动停止，因此不得自动恢复。
    Interrupted,
    /// 因错误中断。是否可自动恢复由分类决定。
    Failed(FailureCategory),
}

/// 根据最后一轮执行与 Goal 状态得出结论。
pub fn assess(snapshot: &SessionSnapshot) -> Assessment {
    let Some(turn) = &snapshot.last_turn else {
        return Assessment::Healthy;
    };
    match turn.outcome {
        TurnOutcome::Failed(category) => Assessment::Failed(category),
        TurnOutcome::InProgress => Assessment::InProgress,
        TurnOutcome::Interrupted => Assessment::Interrupted,
        // 一轮执行可能已正常给出回答，却在收尾的上下文压缩阶段耗尽额度。
        // 此时该轮显示为完成，只有 Goal 状态能反映真实的中断。
        TurnOutcome::Completed if goal_is(snapshot, GoalStatus::UsageLimited) => {
            Assessment::Failed(FailureCategory::QuotaExhausted)
        }
        TurnOutcome::Completed => Assessment::Healthy,
    }
}

fn goal_is(snapshot: &SessionSnapshot, status: GoalStatus) -> bool {
    snapshot.goal.as_ref().is_some_and(|goal| goal.status == status)
}
