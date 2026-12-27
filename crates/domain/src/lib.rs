//! 领域层：定义会话、任务、额度等核心概念，以及外部能力的抽象接口。
//!
//! 本 crate 不依赖任何具体客户端、数据库或操作系统，其余模块都向它靠拢，
//! 从而避免循环依赖，也便于将来接入其他 AI Agent。

pub mod error;
pub mod event;
pub mod failure;
pub mod port;
pub mod resume;
pub mod session;
pub mod settings;
pub mod task;
pub mod task_state;
pub mod usage;

pub use error::{AgentError, DomainError, StorageError};
pub use event::{EventKind, TaskEvent};
pub use failure::FailureCategory;
pub use port::{AgentClient, Clock, SystemClock, TaskRepository};
pub use resume::{ResumeChannel, ResumeMode, ResumeProgress, ResumeReceipt, ResumeRequest};
pub use session::{
    Goal, GoalStatus, SessionId, SessionOverview, SessionSnapshot, SessionSummary, Turn,
    TurnOutcome,
};
pub use settings::Settings;
pub use task::Task;
pub use task_state::TaskState;
pub use usage::{UsageSnapshot, UsageWindow};
