//! 端口：业务层所依赖的外部能力。具体实现位于 adapters、storage 等 crate。

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::error::{AgentError, StorageError};
use crate::event::TaskEvent;
use crate::resume::{ResumeProgress, ResumeReceipt, ResumeRequest};
use crate::session::{SessionId, SessionSnapshot, SessionSummary};
use crate::task::Task;
use crate::usage::UsageSnapshot;

/// AI Agent 客户端的统一接口。接入新的 Agent 时只需实现本接口。
#[async_trait]
pub trait AgentClient: Send + Sync {
    /// 客户端版本，用于兼容性提示。
    async fn version(&self) -> Result<String, AgentError>;

    /// 查询账户额度。
    async fn usage(&self) -> Result<UsageSnapshot, AgentError>;

    /// 按更新时间倒序列出最近的会话。
    async fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError>;

    /// 读取单个会话的执行状态。只读，不会加载或占用会话。
    async fn inspect(&self, id: &SessionId) -> Result<SessionSnapshot, AgentError>;

    /// 请求恢复原会话。成功返回仅代表请求已被接受，不代表任务已经完成。
    async fn resume(&self, request: ResumeRequest) -> Result<ResumeReceipt, AgentError>;

    /// 查询恢复请求的进度。
    async fn progress(
        &self,
        id: &SessionId,
        receipt: &ResumeReceipt,
    ) -> Result<ResumeProgress, AgentError>;

    /// 撤回尚未开始执行的请求。返回 `false` 表示已来不及撤回。
    async fn withdraw(&self, id: &SessionId, receipt: &ResumeReceipt) -> Result<bool, AgentError>;

    /// 释放所有由本进程承载的执行，在服务退出前调用。
    async fn shutdown(&self);
}

/// 任务与日志的持久化接口。
#[async_trait]
pub trait TaskRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Task>, StorageError>;
    async fn find(&self, id: &SessionId) -> Result<Option<Task>, StorageError>;
    async fn save(&self, task: &Task) -> Result<(), StorageError>;
    async fn delete(&self, id: &SessionId) -> Result<bool, StorageError>;
    async fn append_event(&self, event: &TaskEvent) -> Result<(), StorageError>;
    async fn recent_events(&self, limit: u32) -> Result<Vec<TaskEvent>, StorageError>;
}

/// 时钟。抽象出来是为了让调度逻辑可以在测试中使用固定时间。
pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

/// 系统时钟。
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
