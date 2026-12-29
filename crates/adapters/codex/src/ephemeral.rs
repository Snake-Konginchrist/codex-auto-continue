//! 临时会话：只用于发送一条消息。
//!
//! 会话不会写入磁盘，因此不会出现在用户的会话列表中，也不会累积上下文。

use std::time::Duration;

use cac_domain::AgentError;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::time::timeout;

use crate::protocol::{ThreadStartResponse, TurnCompleted, TurnStatusWire, method};
use crate::rpc::{CodexCommand, Notification, RpcClient};

const TURN_TIMEOUT: Duration = Duration::from_secs(60);

pub(crate) async fn send(
    command: &CodexCommand,
    message: &str,
    model: Option<&str>,
) -> Result<(), AgentError> {
    let (rpc, mut notifications) = RpcClient::connect(command).await?;
    let result = run(&rpc, &mut notifications, message, model).await;
    rpc.close().await;
    result
}

async fn run(
    rpc: &RpcClient,
    notifications: &mut mpsc::UnboundedReceiver<Notification>,
    message: &str,
    model: Option<&str>,
) -> Result<(), AgentError> {
    let params = json!({
        "ephemeral": true,
        // 空值表示使用用户在 Codex 中设置的默认模型。
        "model": model,
        // 使用与任何项目无关的目录，避免读取用户的项目说明而增加消耗。
        "cwd": std::env::temp_dir(),
        "disableImplicitProjectTrust": true,
        "approvalPolicy": "never",
        "sandbox": "read-only",
    });
    let response: ThreadStartResponse = rpc.call(method::THREAD_START, params).await?;
    let thread = response.thread.id;
    let params = json!({
        "threadId": thread,
        "input": [{ "type": "text", "text": message }],
        "effort": "low",
    });
    rpc.call::<Value>(method::TURN_START, params).await?;
    match timeout(TURN_TIMEOUT, completed(notifications, &thread)).await {
        Ok(result) => result,
        Err(_) => Err(AgentError::Timeout(method::TURN_START.to_owned())),
    }
}

async fn completed(
    notifications: &mut mpsc::UnboundedReceiver<Notification>,
    thread: &str,
) -> Result<(), AgentError> {
    while let Some(notification) = notifications.recv().await {
        if notification.method != method::TURN_COMPLETED {
            continue;
        }
        let Ok(done) = serde_json::from_value::<TurnCompleted>(notification.params) else {
            continue;
        };
        if done.thread_id != thread {
            continue;
        }
        return match done.turn.status {
            TurnStatusWire::Completed => Ok(()),
            status => Err(AgentError::Rejected {
                method: method::TURN_START.to_owned(),
                message: format!("turn ended as {status:?}"),
            }),
        };
    }
    Err(AgentError::Unavailable("app-server exited early".to_owned()))
}
