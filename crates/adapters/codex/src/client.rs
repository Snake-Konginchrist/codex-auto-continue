//! 统一客户端接口的 Codex 实现。

use std::sync::Arc;

use async_trait::async_trait;
use cac_domain::{
    AgentClient, AgentError, ResumeChannel, ResumeProgress, ResumeReceipt, ResumeRequest,
    SessionId, SessionSnapshot, SessionSummary, UsageSnapshot,
};
use chrono::Utc;
use serde_json::{Value, json};
use tokio::sync::Mutex;

use crate::handoff;
use crate::mapping;
use crate::owned::{OwnedRuns, StartError};
use crate::protocol::{
    GoalGetResponse, Page, RateLimitsResponse, ThreadReadResponse, ThreadWire, TurnWire, method,
};
use crate::rpc::{CodexCommand, RpcClient};

/// 扫描范围包含所有由用户发起的会话，但不包含子代理会话。
const SOURCE_KINDS: [&str; 4] = ["cli", "vscode", "exec", "appServer"];
const PAGE_SIZE: usize = 100;

/// 查找 Codex 可执行文件的函数。每次建立连接都会重新查找，以适应升级和配置变更。
type Locator = Arc<dyn Fn() -> Option<CodexCommand> + Send + Sync>;

/// Codex 客户端。
///
/// `monitor` 是一条长期连接，只用于读取状态和操作消息队列，从不加载会话，
/// 因此不会占用任何会话的写锁。
pub struct CodexClient {
    locate: Locator,
    monitor: Mutex<Option<Arc<RpcClient>>>,
    owned: OwnedRuns,
}

impl CodexClient {
    pub fn new(locate: impl Fn() -> Option<CodexCommand> + Send + Sync + 'static) -> Self {
        Self { locate: Arc::new(locate), monitor: Mutex::new(None), owned: OwnedRuns::default() }
    }

    fn command(&self) -> Result<CodexCommand, AgentError> {
        (self.locate)().ok_or_else(|| {
            AgentError::Unavailable(
                "codex executable not found; install Codex or set codex_path".to_owned(),
            )
        })
    }

    /// 取得监视连接，断开时自动重连。
    async fn monitor(&self) -> Result<Arc<RpcClient>, AgentError> {
        let mut slot = self.monitor.lock().await;
        if let Some(rpc) = slot.as_ref().filter(|rpc| !rpc.is_closed()) {
            return Ok(Arc::clone(rpc));
        }
        // 监视连接不加载会话，通知没有用处，直接丢弃接收端。
        let (rpc, _) = RpcClient::connect(&self.command()?).await?;
        let rpc = Arc::new(rpc);
        *slot = Some(Arc::clone(&rpc));
        Ok(rpc)
    }

    async fn read_summary(
        &self,
        rpc: &RpcClient,
        id: &SessionId,
    ) -> Result<SessionSummary, AgentError> {
        let response: ThreadReadResponse =
            rpc.call(method::THREAD_READ, json!({ "threadId": id })).await?;
        Ok(mapping::summary(response.thread))
    }
}

#[async_trait]
impl AgentClient for CodexClient {
    async fn version(&self) -> Result<String, AgentError> {
        Ok(mapping::version(self.monitor().await?.user_agent()))
    }

    async fn usage(&self) -> Result<UsageSnapshot, AgentError> {
        let response: RateLimitsResponse =
            self.monitor().await?.call(method::RATE_LIMITS_READ, Value::Null).await?;
        Ok(mapping::usage(response, Utc::now()))
    }

    async fn list_sessions(&self, limit: usize) -> Result<Vec<SessionSummary>, AgentError> {
        let rpc = self.monitor().await?;
        let mut sessions = Vec::new();
        let mut cursor: Option<String> = None;
        while sessions.len() < limit {
            let params = json!({
                "limit": (limit - sessions.len()).min(PAGE_SIZE),
                "cursor": cursor,
                "sortKey": "updated_at",
                "sourceKinds": SOURCE_KINDS,
                // 空列表表示不限制模型提供方，默认只会返回当前提供方的会话。
                "modelProviders": [],
            });
            let page: Page<ThreadWire> = rpc.call(method::THREAD_LIST, params).await?;
            sessions.extend(page.data.into_iter().map(mapping::summary));
            cursor = page.next_cursor;
            if cursor.is_none() {
                break;
            }
        }
        Ok(sessions)
    }

    async fn inspect(&self, id: &SessionId) -> Result<SessionSnapshot, AgentError> {
        let rpc = self.monitor().await?;
        let summary = self.read_summary(&rpc, id).await?;
        let params = json!({ "threadId": id, "limit": 1, "itemsView": "notLoaded" });
        let turns: Page<TurnWire> = rpc.call(method::TURNS_LIST, params).await?;
        // 用户可能关闭了 Goal 功能，此时按没有目标处理，不影响普通续跑。
        let goal =
            match rpc.call::<GoalGetResponse>(method::GOAL_GET, json!({ "threadId": id })).await {
                Ok(response) => response.goal.map(mapping::goal),
                Err(AgentError::Rejected { .. }) => None,
                Err(error) => return Err(error),
            };
        Ok(SessionSnapshot {
            summary,
            last_turn: turns.data.into_iter().next().map(mapping::turn),
            goal,
        })
    }

    async fn resume(&self, request: ResumeRequest) -> Result<ResumeReceipt, AgentError> {
        match self.owned.start(&self.command()?, &request).await {
            Ok(receipt) => Ok(receipt),
            Err(StartError::Other(error)) => Err(error),
            Err(StartError::CannotLoad(reason)) => {
                // 协议没有为“已被占用”提供专门的错误码。会话能正常读取却不能加载，
                // 即可认定被其他进程持有，无需依赖错误文本。
                let rpc = self.monitor().await?;
                self.read_summary(&rpc, &request.session_id).await?;
                tracing::info!(session = %request.session_id, %reason, "会话被占用，改用消息队列");
                handoff::start(&rpc, &request).await
            }
        }
    }

    async fn progress(
        &self,
        id: &SessionId,
        receipt: &ResumeReceipt,
    ) -> Result<ResumeProgress, AgentError> {
        if receipt.channel == ResumeChannel::Owned {
            return Ok(self.owned.progress(id));
        }
        let rpc = self.monitor().await?;
        if handoff::is_queued(&rpc, id, receipt).await? {
            return Ok(ResumeProgress::Pending);
        }
        Ok(handoff::progress_of(&self.inspect(id).await?, receipt, Utc::now()))
    }

    async fn withdraw(&self, id: &SessionId, receipt: &ResumeReceipt) -> Result<bool, AgentError> {
        match receipt.channel {
            // 自有通道一经接受就已开始执行，不存在排队阶段。
            ResumeChannel::Owned => Ok(false),
            ResumeChannel::HandedOff => {
                handoff::withdraw(self.monitor().await?.as_ref(), id, receipt).await
            }
        }
    }

    async fn shutdown(&self) {
        self.owned.shutdown().await;
        if let Some(rpc) = self.monitor.lock().await.take().and_then(Arc::into_inner) {
            rpc.close().await;
        }
    }
}
