//! 领域层：定义会话、任务、额度等核心概念，以及外部能力的抽象接口。
//!
//! 本 crate 不依赖任何具体客户端、数据库或操作系统，其余模块都向它靠拢，
//! 从而避免循环依赖，也便于将来接入其他 AI Agent。

pub mod active_hours;
pub mod agent_model;
pub mod error;
pub mod event;
pub mod failure;
pub mod hold;
pub mod notice;
pub mod port;
pub mod resume;
pub mod session;
pub mod settings;
pub mod stats;
pub mod task;
pub mod task_state;
pub mod usage;

pub use active_hours::ActiveHours;
pub use agent_model::AgentModel;
pub use error::{AgentError, DomainError, StorageError};
pub use event::{EventKind, TaskEvent};
pub use failure::FailureCategory;
pub use hold::Hold;
pub use notice::{Notice, NoticeKind, Notifier};
pub use port::{AgentClient, Clock, SystemClock, TaskRepository, WakeLock};
pub use resume::{ResumeChannel, ResumeMode, ResumeProgress, ResumeReceipt, ResumeRequest};
pub use session::{
    Goal, GoalStatus, SessionId, SessionOverview, SessionSnapshot, SessionSummary, Turn,
    TurnOutcome,
};
pub use settings::Settings;
pub use stats::{InterruptionCount, RecoveryStats};
pub use task::Task;
pub use task_state::TaskState;
pub use usage::{UsageSnapshot, UsageWindow};
