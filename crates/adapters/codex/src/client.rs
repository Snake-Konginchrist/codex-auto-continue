//! 统一客户端接口的 Codex 实现。

use std::collections::HashSet;

use async_trait::async_trait;
use cac_domain::{
    AgentClient, AgentError, AgentModel, ResumeChannel, ResumeProgress, ResumeReceipt,
    ResumeRequest, SessionId, SessionSnapshot, SessionSummary, UsageSnapshot,
};
use chrono::Utc;
use serde_json::{Value, json};

use crate::ephemeral;
use crate::handoff;
use crate::identity;
use crate::mapping;
use crate::monitor::MonitorConnection;
use crate::owned::{OwnedRuns, StartError};
use crate::protocol::{
    GoalGetResponse, ModelWire, Page, RateLimitsResponse, ThreadReadResponse, ThreadWire, TurnWire,
    method,
};
use crate::rpc::{CodexCommand, RpcClient};

/// 扫描范围包含所有由用户发起的会话，但不包含子代理会话。
const SOURCE_KINDS: [&str; 4] = ["cli", "vscode", "exec", "appServer"];
const PAGE_SIZE: usize = 100;

/// Codex 客户端。
pub struct CodexClient {
    monitor: MonitorConnection,
    owned: OwnedRuns,
}

impl CodexClient {
    pub fn new(locate: impl Fn() -> Option<CodexCommand> + Send + Sync + 'static) -> Self {
        Self { monitor: MonitorConnection::new(locate), owned: OwnedRuns::default() }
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
        Ok(mapping::version(self.monitor.get().await?.user_agent()))
    }

    async fn usage(&self) -> Result<UsageSnapshot, AgentError> {
        let response: RateLimitsResponse =
            self.monitor.get().await?.call(method::RATE_LIMITS_READ, Value::Null).await?;
        Ok(mapping::usage(response, Utc::now()))
    }

    fn account_marker(&self) -> Option<u64> {
        let command = self.monitor.command().ok()?;
        identity::account(&command).map(|account| account.marker())
    }

    async fn models(&self) -> Result<Vec<AgentModel>, AgentError> {
        // 数量很少，默认的一页就能包含全部，因此不翻页。
        let page: Page<ModelWire> =
            self.monitor.get().await?.call(method::MODEL_LIST, json!({})).await?;
        Ok(page.data.into_iter().map(mapping::model).collect())
    }

    async fn send_ephemeral(&self, message: &str, model: Option<&str>) -> Result<(), AgentError> {
        ephemeral::send(&self.monitor.command()?, message, model).await
    }

    async fn list_sessions(&self) -> Result<Vec<SessionSummary>, AgentError> {
        // 每轮扫描都从列出会话开始，在这里检查可以保证整轮使用同一个版本与账号。
        self.monitor.renew_if_changed().await;
        let rpc = self.monitor.get().await?;
        let mut sessions = Vec::new();
        // 翻页期间会话可能因更新而移动位置，导致同一会话出现两次。
        let mut seen = HashSet::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = json!({
                "limit": PAGE_SIZE,
                "cursor": cursor,
                "sortKey": "updated_at",
                "sourceKinds": SOURCE_KINDS,
                // 空列表表示不限制模型提供方，默认只会返回当前提供方的会话。
                "modelProviders": [],
                // 只查询索引。否则每次都会逐个检查会话文件，几百个会话就需要十多秒。
                "useStateDbOnly": true,
            });
            let page: Page<ThreadWire> = rpc.call(method::THREAD_LIST, params).await?;
            let known = sessions.len();
            sessions.extend(
                page.data
                    .into_iter()
                    .map(mapping::summary)
                    .filter(|new| seen.insert(new.id.clone())),
            );
            cursor = page.next_cursor;
            // 整页都没有新会话说明游标不再前进，避免无限循环。
            if cursor.is_none() || sessions.len() == known {
                return Ok(sessions);
            }
        }
    }

    async fn inspect(&self, id: &SessionId) -> Result<SessionSnapshot, AgentError> {
        let rpc = self.monitor.get().await?;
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
        match self.owned.start(&self.monitor.command()?, &request).await {
            Ok(receipt) => Ok(receipt),
            Err(StartError::Other(error)) => Err(error),
            Err(StartError::CannotLoad(reason)) => {
                // 协议没有为“已被占用”提供专门的错误码。会话能正常读取却不能加载，
                // 即可认定被其他进程持有，无需依赖错误文本。
                let rpc = self.monitor.get().await?;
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
        let rpc = self.monitor.get().await?;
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
                handoff::withdraw(self.monitor.get().await?.as_ref(), id, receipt).await
            }
        }
    }

    async fn shutdown(&self) {
        self.owned.shutdown().await;
        self.monitor.close().await;
    }
}
