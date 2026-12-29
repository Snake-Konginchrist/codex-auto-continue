//! 各层共用的错误类型。错误按“调用方应如何处理”划分，而不是按来源划分。
//!
//! 错误文本统一使用英文，面向日志、命令行以及跨国用户的问题反馈。

use thiserror::Error;

use crate::task_state::TaskState;

/// 违反领域规则的错误。
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DomainError {
    /// 状态机不允许的转换，说明调用顺序有误。
    #[error("task cannot change from {from} to {to}")]
    InvalidTransition { from: TaskState, to: TaskState },
    /// 配置项取值不合理。
    #[error("invalid setting {field}: {reason}")]
    InvalidSetting { field: &'static str, reason: String },
    /// 无法识别的时间段。多项设置使用时间段，因此不包含设置名称。
    #[error("expected two different times such as 22:00-08:00")]
    InvalidHours,
}

/// 与外部 Agent 客户端交互时的错误。
#[derive(Debug, Error)]
pub enum AgentError {
    /// 客户端进程无法启动或连接已断开，可稍后重试。
    #[error("cannot reach Codex: {0}")]
    Unavailable(String),
    /// 请求在限定时间内没有响应，可稍后重试。
    #[error("Codex request timed out: {0}")]
    Timeout(String),
    /// 客户端明确拒绝了请求，原样重试通常没有意义。
    #[error("Codex rejected {method}: {message}")]
    Rejected { method: String, message: String },
    /// 返回内容与预期不符，多半是客户端版本不兼容。
    #[error("unexpected Codex response to {method}: {message}")]
    Protocol { method: String, message: String },
}

/// 持久化错误。业务层只关心操作失败，不关心底层数据库类型。
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Database(String),
    #[error("corrupted database record: {0}")]
    Corrupted(String),
}
