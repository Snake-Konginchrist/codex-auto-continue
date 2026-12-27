//! 恢复请求与回执。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::session::{GoalStatus, SessionId};

/// 恢复方式。两者效果不同，必须明确区分。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum ResumeMode {
    /// 恢复原生 Goal：把目标重新激活，由客户端自主连续执行多轮。
    ///
    /// `previous` 用于交接失败时把目标还原，避免留下“激活但无人执行”的状态。
    NativeGoal { previous: GoalStatus },
    /// 普通消息续跑：向原会话发送一条消息，只触发一轮执行。
    Message,
}

/// 一次恢复请求。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResumeRequest {
    pub session_id: SessionId,
    pub mode: ResumeMode,
    /// 续跑消息。恢复 Goal 时，若会话由其他进程持有，也需要它来唤醒对方。
    pub message: String,
    /// 触发恢复的那一轮执行，用来判断新的一轮是否已经开始。
    pub baseline_turn_id: Option<String>,
    /// 幂等键。相同的键不会重复投递消息。
    pub idempotency_key: String,
}

/// 恢复所走的通道。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResumeChannel {
    /// 会话没有被其他进程占用，由后台服务自己承载执行。
    Owned,
    /// 会话正被桌面端或终端打开，通过官方消息队列交给对方执行。
    HandedOff,
}

/// 恢复请求的回执，持久化后可用于跨重启跟踪进度。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResumeReceipt {
    pub channel: ResumeChannel,
    pub mode: ResumeMode,
    pub baseline_turn_id: Option<String>,
    /// 队列条目 ID，仅交接通道有值。
    pub queue_item_id: Option<String>,
    pub requested_at: DateTime<Utc>,
}

/// 恢复请求的执行进度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResumeProgress {
    /// 已投递，但对方尚未开始执行。
    Pending,
    Running,
    /// 执行已停止，需要重新检查会话得出最终结论。
    Settled,
    /// 承载执行的进程已不存在，例如后台服务自身重启过。
    Lost,
}
