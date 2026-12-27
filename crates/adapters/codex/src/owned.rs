//! 自有通道：会话没有被占用时，由本进程启动独立的 app-server 承载执行。
//!
//! 每次恢复使用独立的子进程，执行结束立即退出，从而尽快释放会话写锁，
//! 让用户可以随时在桌面端或终端重新打开该会话。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cac_domain::{
    AgentError, GoalStatus, ResumeChannel, ResumeMode, ResumeProgress, ResumeReceipt,
    ResumeRequest, SessionId,
};
use chrono::Utc;
use serde_json::{Value, json};
use tokio::sync::{mpsc, watch};
use tokio::time::timeout;

use crate::handoff::set_goal;
use crate::protocol::{GoalGetResponse, GoalStatusWire, method};
use crate::rpc::{CodexCommand, Notification, RpcClient};

/// 一轮结束后等待下一轮开始的时间。原生 Goal 会在空闲后立即自动开始下一轮。
const NEXT_TURN_GRACE: Duration = Duration::from_secs(15);

/// 请求被接受后等待首轮开始的时间。目标可能因设置限制而没有真正启动。
const FIRST_TURN_GRACE: Duration = Duration::from_secs(60);

/// 会话无法由本进程加载，通常是因为已被其他进程持有。
pub(crate) enum StartError {
    CannotLoad(AgentError),
    Other(AgentError),
}

struct Run {
    progress: ResumeProgress,
    stop: watch::Sender<bool>,
    supervisor: tokio::task::JoinHandle<()>,
}

/// 由本进程承载的全部执行。使用同步锁，临界区内没有异步操作。
#[derive(Default, Clone)]
pub(crate) struct OwnedRuns {
    runs: Arc<Mutex<HashMap<SessionId, Run>>>,
}

impl OwnedRuns {
    /// 加载会话并开始执行。
    pub async fn start(
        &self,
        command: &CodexCommand,
        request: &ResumeRequest,
    ) -> Result<ResumeReceipt, StartError> {
        let (rpc, notifications) = RpcClient::connect(command).await.map_err(StartError::Other)?;
        if let Err(error) = begin(&rpc, request).await {
            rpc.close().await;
            return Err(error);
        }
        let (stop, stopped) = watch::channel(false);
        // 持锁期间启动监护任务，保证它更新进度时记录已经存在。
        let mut runs = self.lock();
        let supervisor = tokio::spawn(supervise(
            self.clone(),
            rpc,
            request.session_id.clone(),
            notifications,
            stopped,
        ));
        let run = Run { progress: ResumeProgress::Running, stop, supervisor };
        runs.insert(request.session_id.clone(), run);
        Ok(ResumeReceipt {
            channel: ResumeChannel::Owned,
            mode: request.mode.clone(),
            baseline_turn_id: request.baseline_turn_id.clone(),
            queue_item_id: None,
            requested_at: Utc::now(),
        })
    }

    /// 查询进度。没有记录说明后台服务重启过，执行已随旧进程终止。
    pub fn progress(&self, id: &SessionId) -> ResumeProgress {
        self.lock().get(id).map_or(ResumeProgress::Lost, |run| run.progress)
    }

    /// 停止全部执行并等待子进程退出。
    pub async fn shutdown(&self) {
        let runs: Vec<Run> = self.lock().drain().map(|(_, run)| run).collect();
        for run in &runs {
            // 接收端已关闭说明执行早已结束。
            let _ = run.stop.send(true);
        }
        for run in runs {
            let _ = run.supervisor.await;
        }
    }

    fn finish(&self, id: &SessionId, progress: ResumeProgress) {
        if let Some(run) = self.lock().get_mut(id) {
            run.progress = progress;
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<SessionId, Run>> {
        self.runs.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn begin(rpc: &RpcClient, request: &ResumeRequest) -> Result<(), StartError> {
    // 不覆盖模型、权限和推理强度，让会话沿用原有设置，包括 Persistent 模式。
    let params = json!({ "threadId": request.session_id, "excludeTurns": true });
    rpc.call::<Value>(method::THREAD_RESUME, params).await.map_err(|error| match error {
        AgentError::Rejected { .. } => StartError::CannotLoad(error),
        other => StartError::Other(other),
    })?;
    match request.mode {
        // 会话空闲时激活目标，Codex 会立即开始自主执行，不需要额外的消息。
        ResumeMode::NativeGoal { .. } => {
            set_goal(rpc, &request.session_id, GoalStatus::Active).await.map_err(StartError::Other)
        }
        ResumeMode::Message => {
            let params = json!({
                "threadId": request.session_id,
                "input": [{ "type": "text", "text": request.message }],
                "clientUserMessageId": request.idempotency_key,
            });
            rpc.call::<Value>(method::TURN_START, params).await.map(drop).map_err(StartError::Other)
        }
    }
}

/// 监护一次执行，直到它自然结束、进程退出或被要求停止。
async fn supervise(
    runs: OwnedRuns,
    rpc: RpcClient,
    id: SessionId,
    mut notifications: mpsc::UnboundedReceiver<Notification>,
    mut stopped: watch::Receiver<bool>,
) {
    let progress = tokio::select! {
        progress = follow(&rpc, &id, &mut notifications) => progress,
        _ = stopped.changed() => ResumeProgress::Lost,
    };
    // 先释放会话再公布结果，避免调度器看到“已结束”时会话锁仍未释放。
    rpc.close().await;
    runs.finish(&id, progress);
}

async fn follow(
    rpc: &RpcClient,
    id: &SessionId,
    notifications: &mut mpsc::UnboundedReceiver<Notification>,
) -> ResumeProgress {
    // 单轮执行可能持续数小时，因此执行期间不设超时，只在两轮之间计时。
    let mut turn_active = false;
    let mut grace = FIRST_TURN_GRACE;
    loop {
        let next = if turn_active {
            notifications.recv().await
        } else {
            match timeout(grace, notifications.recv()).await {
                Ok(next) => next,
                Err(_) => return ResumeProgress::Settled,
            }
        };
        let Some(notification) = next else {
            return ResumeProgress::Lost;
        };
        // 子代理的通知也会经过同一连接，只关心主会话。
        let thread = notification.params.get("threadId").and_then(Value::as_str);
        if thread != Some(id.as_str()) {
            continue;
        }
        match notification.method.as_str() {
            method::TURN_STARTED => turn_active = true,
            method::TURN_COMPLETED => {
                if !goal_is_active(rpc, id).await {
                    return ResumeProgress::Settled;
                }
                turn_active = false;
                grace = NEXT_TURN_GRACE;
            }
            _ => {}
        }
    }
}

async fn goal_is_active(rpc: &RpcClient, id: &SessionId) -> bool {
    match rpc.call::<GoalGetResponse>(method::GOAL_GET, json!({ "threadId": id })).await {
        Ok(response) => response.goal.is_some_and(|goal| goal.status == GoalStatusWire::Active),
        Err(error) => {
            tracing::debug!(session = %id, %error, "读取 Goal 失败，按没有目标处理");
            false
        }
    }
}
