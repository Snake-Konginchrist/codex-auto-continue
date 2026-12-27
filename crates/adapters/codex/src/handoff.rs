//! 交接通道：会话正被桌面端或终端打开时，由持有者自己继续执行。
//!
//! Codex 用写锁保证一个会话同时只有一个进程写入。会话被占用时，本进程既不能
//! 也不应该抢占。官方的消息队列保存在共享数据库中，持有会话的进程大约每 10 秒
//! 检查一次并取出执行，因此续跑会真实地发生在用户打开的那个对话里。

use cac_domain::{
    AgentError, GoalStatus, ResumeChannel, ResumeMode, ResumeProgress, ResumeReceipt,
    ResumeRequest, SessionId, SessionSnapshot, TurnOutcome,
};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};

use crate::mapping::goal_status_name;
use crate::protocol::{Page, QueueAddResponse, QueueDeleteResponse, QueuedSubmissionWire, method};
use crate::rpc::RpcClient;

/// 超过这个时间没有任何更新，就认为执行已经停止。
///
/// 从其他进程看来，“正在执行”与“被用户打断”都显示为 interrupted，
/// 只能借助最后更新时间加以区分。
const STALE_MINUTES: i64 = 30;

/// 把恢复请求放入会话的消息队列。
pub(crate) async fn start(
    rpc: &RpcClient,
    request: &ResumeRequest,
) -> Result<ResumeReceipt, AgentError> {
    // 必须先激活目标再唤醒会话：持有者在新一轮开始时读取目标状态，
    // 这一轮结束后会自行连续执行。仅修改状态并不会唤醒对方。
    if matches!(request.mode, ResumeMode::NativeGoal { .. }) {
        set_goal(rpc, &request.session_id, GoalStatus::Active).await?;
    }
    match enqueue(rpc, request).await {
        Ok(queue_item_id) => Ok(ResumeReceipt {
            channel: ResumeChannel::HandedOff,
            mode: request.mode.clone(),
            baseline_turn_id: request.baseline_turn_id.clone(),
            queue_item_id: Some(queue_item_id),
            requested_at: Utc::now(),
        }),
        Err(error) => {
            restore_goal(rpc, &request.session_id, &request.mode).await;
            Err(error)
        }
    }
}

async fn enqueue(rpc: &RpcClient, request: &ResumeRequest) -> Result<String, AgentError> {
    // 上次投递可能已成功但没来得及记录回执，先按幂等键查找，避免重复发送。
    let existing = queue(rpc, &request.session_id)
        .await?
        .into_iter()
        .find(|item| item.client_user_message_id == request.idempotency_key);
    if let Some(item) = existing {
        return Ok(item.id);
    }
    let params = json!({
        "threadId": request.session_id,
        "input": [{ "type": "text", "text": request.message }],
        "clientUserMessageId": request.idempotency_key,
    });
    let response: QueueAddResponse = rpc.call(method::QUEUE_ADD, params).await?;
    Ok(response.queued_submission.id)
}

/// 根据队列与会话状态推断进度。
pub(crate) async fn is_queued(
    rpc: &RpcClient,
    id: &SessionId,
    receipt: &ResumeReceipt,
) -> Result<bool, AgentError> {
    let items = queue(rpc, id).await?;
    Ok(items.iter().any(|item| Some(&item.id) == receipt.queue_item_id.as_ref()))
}

pub(crate) fn progress_of(
    snapshot: &SessionSnapshot,
    receipt: &ResumeReceipt,
    now: DateTime<Utc>,
) -> ResumeProgress {
    let Some(turn) = &snapshot.last_turn else {
        return ResumeProgress::Pending;
    };
    if Some(&turn.id) == receipt.baseline_turn_id.as_ref() {
        return ResumeProgress::Pending;
    }
    let goal_active = snapshot.goal.as_ref().is_some_and(|goal| goal.status == GoalStatus::Active);
    let stale = now - snapshot.summary.updated_at > TimeDelta::minutes(STALE_MINUTES);
    match turn.outcome {
        TurnOutcome::Failed(_) => ResumeProgress::Settled,
        TurnOutcome::Completed if !goal_active => ResumeProgress::Settled,
        _ if stale => ResumeProgress::Settled,
        _ => ResumeProgress::Running,
    }
}

/// 撤回尚未被取走的消息，并还原目标状态。
pub(crate) async fn withdraw(
    rpc: &RpcClient,
    id: &SessionId,
    receipt: &ResumeReceipt,
) -> Result<bool, AgentError> {
    let params = json!({ "threadId": id, "queuedSubmissionId": receipt.queue_item_id });
    let response: QueueDeleteResponse = rpc.call(method::QUEUE_DELETE, params).await?;
    if response.deleted {
        restore_goal(rpc, id, &receipt.mode).await;
    }
    Ok(response.deleted)
}

pub(crate) async fn set_goal(
    rpc: &RpcClient,
    id: &SessionId,
    status: GoalStatus,
) -> Result<(), AgentError> {
    // 标明是自动操作，Codex 不会把它当作用户本人的授权。
    let params =
        json!({ "threadId": id, "status": goal_status_name(status), "origin": "automatic" });
    rpc.call::<Value>(method::GOAL_SET, params).await.map(drop)
}

async fn restore_goal(rpc: &RpcClient, id: &SessionId, mode: &ResumeMode) {
    let ResumeMode::NativeGoal { previous } = mode else {
        return;
    };
    if let Err(error) = set_goal(rpc, id, *previous).await {
        tracing::warn!(session = %id, %error, "还原 Goal 状态失败");
    }
}

async fn queue(rpc: &RpcClient, id: &SessionId) -> Result<Vec<QueuedSubmissionWire>, AgentError> {
    let page: Page<QueuedSubmissionWire> =
        rpc.call(method::QUEUE_LIST, json!({ "threadId": id, "limit": 100 })).await?;
    Ok(page.data)
}
