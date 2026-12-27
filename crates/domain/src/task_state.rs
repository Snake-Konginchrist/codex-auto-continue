//! 任务状态机。
//!
//! 主流程：
//!
//! ```text
//! Watching ──检测到可恢复中断──▶ WaitingQuota / WaitingRetry
//!    ▲                                   │ 条件满足
//!    │                                   ▼
//!    └──执行成功── Running ◀──对方开始执行── Resuming
//! ```
//!
//! 任何状态都可以被用户暂停；无法自动处理时进入 `NeedsAttention`。

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    /// 监视中，会话目前没有中断。
    Watching,
    /// 等待使用额度恢复。
    WaitingQuota,
    /// 等待退避时间结束后重试。
    WaitingRetry,
    /// 恢复请求已发出，等待开始执行。
    Resuming,
    /// 恢复后的执行正在进行。
    Running,
    /// 被用户暂停。
    Paused,
    /// 无法自动恢复，需要用户处理。
    NeedsAttention,
}

impl TaskState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Watching => "watching",
            Self::WaitingQuota => "waiting_quota",
            Self::WaitingRetry => "waiting_retry",
            Self::Resuming => "resuming",
            Self::Running => "running",
            Self::Paused => "paused",
            Self::NeedsAttention => "needs_attention",
        }
    }

    /// 是否正在等待恢复条件。
    pub fn is_waiting(self) -> bool {
        matches!(self, Self::WaitingQuota | Self::WaitingRetry)
    }

    /// 是否占用并发名额。
    pub fn is_in_flight(self) -> bool {
        matches!(self, Self::Resuming | Self::Running)
    }

    /// 判断状态转换是否合法。
    pub fn can_become(self, next: Self) -> bool {
        if self == next {
            return true;
        }
        match (self, next) {
            // 用户随时可以暂停，任何阶段也都可能遇到无法处理的问题。
            (_, Self::Paused | Self::NeedsAttention) => true,
            // 暂停或求助后只能回到监视状态，由下一次检查重新判断，避免沿用过期结论。
            (Self::Paused | Self::NeedsAttention, to) => to == Self::Watching,
            (_, Self::Watching | Self::WaitingQuota | Self::WaitingRetry) => true,
            (from, Self::Resuming) => from.is_waiting(),
            (from, Self::Running) => from == Self::Resuming,
        }
    }
}

impl fmt::Display for TaskState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TaskState {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        [
            Self::Watching,
            Self::WaitingQuota,
            Self::WaitingRetry,
            Self::Resuming,
            Self::Running,
            Self::Paused,
            Self::NeedsAttention,
        ]
        .into_iter()
        .find(|state| state.as_str() == value)
        .ok_or_else(|| format!("unknown task state {value}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_main_recovery_path() {
        assert!(TaskState::Watching.can_become(TaskState::WaitingQuota));
        assert!(TaskState::WaitingQuota.can_become(TaskState::Resuming));
        assert!(TaskState::Resuming.can_become(TaskState::Running));
        assert!(TaskState::Running.can_become(TaskState::Watching));
    }

    #[test]
    fn cannot_resume_without_waiting_first() {
        assert!(!TaskState::Watching.can_become(TaskState::Resuming));
        assert!(!TaskState::Paused.can_become(TaskState::Resuming));
        assert!(!TaskState::NeedsAttention.can_become(TaskState::Running));
    }

    #[test]
    fn text_form_round_trips() {
        assert_eq!("waiting_quota".parse(), Ok(TaskState::WaitingQuota));
        assert!("bogus".parse::<TaskState>().is_err());
    }
}
