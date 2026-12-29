//! 端口：业务层所依赖的外部能力。具体实现位于 adapters、storage 等 crate。

use async_trait::async_trait;
use chrono::{DateTime, Local, NaiveTime, Utc};

use crate::agent_model::AgentModel;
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

    /// 当前登录账号的标记，切换账号后随之改变；无法得知时返回空。
    ///
    /// 只读取本地文件的属性，不访问网络，也不读取凭据，因此可以频繁调用。
    fn account_marker(&self) -> Option<u64>;

    /// 列出当前账号可以使用的模型。
    async fn models(&self) -> Result<Vec<AgentModel>, AgentError>;

    /// 在临时会话中发送一条消息并等待答复，不会留下会话记录。未指定模型时使用默认模型。
    async fn send_ephemeral(&self, message: &str, model: Option<&str>) -> Result<(), AgentError>;

    /// 按更新时间倒序列出全部会话。
    async fn list_sessions(&self) -> Result<Vec<SessionSummary>, AgentError>;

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

    /// 用户所在时区的当前时间，用于判断允许恢复的时间段。
    fn local_time(&self) -> NaiveTime {
        self.now().with_timezone(&Local).time()
    }
}

/// 阻止电脑自动睡眠的能力。
pub trait WakeLock: Send + Sync {
    /// 重复设置为相同的值没有副作用。
    fn set(&self, active: bool);
}

/// 系统时钟。
#[derive(Debug, Default, Clone, Copy)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}
