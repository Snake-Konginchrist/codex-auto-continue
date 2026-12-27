//! 与 app-server 子进程之间的 JSON-RPC 连接，每行一条消息。

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use cac_domain::AgentError;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

use crate::protocol::{InitializeResponse, method};
use crate::unattended;

/// 恢复长会话时需要读取大量历史，因此超时设得较宽。
const CALL_TIMEOUT: Duration = Duration::from_secs(90);
const CLOSE_TIMEOUT: Duration = Duration::from_secs(5);

/// 启动 Codex 的命令。
#[derive(Debug, Clone, Default)]
pub struct CodexCommand {
    pub program: PathBuf,
    /// 额外的环境变量，例如用于隔离测试环境的 `CODEX_HOME`。
    pub env: Vec<(String, String)>,
}

/// 服务端通知。
#[derive(Debug)]
pub(crate) struct Notification {
    pub method: String,
    pub params: Value,
}

/// 等待答复的请求。使用同步锁，因为临界区内没有异步操作。
type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;

pub(crate) struct RpcClient {
    outgoing: mpsc::UnboundedSender<Value>,
    pending: Pending,
    closed: Arc<AtomicBool>,
    next_id: AtomicU64,
    child: tokio::sync::Mutex<Child>,
    user_agent: String,
}

impl RpcClient {
    /// 启动 app-server 并完成握手。返回的接收端在进程退出后关闭。
    pub async fn connect(
        command: &CodexCommand,
    ) -> Result<(Self, mpsc::UnboundedReceiver<Notification>), AgentError> {
        let mut process = Command::new(&command.program);
        process
            .arg("app-server")
            .envs(command.env.iter().cloned())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        // Windows 下避免弹出控制台窗口（CREATE_NO_WINDOW）。
        #[cfg(windows)]
        process.creation_flags(0x0800_0000);
        let mut child = process.spawn().map_err(|error| {
            AgentError::Unavailable(format!("{}: {error}", command.program.display()))
        })?;
        let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return Err(AgentError::Unavailable("cannot open process pipes".to_owned()));
        };

        let (outgoing, outgoing_rx) = mpsc::unbounded_channel();
        let (notify, notifications) = mpsc::unbounded_channel();
        let pending = Pending::default();
        let closed = Arc::new(AtomicBool::new(false));
        tokio::spawn(write_loop(stdin, outgoing_rx));
        tokio::spawn(read_loop(
            stdout,
            Arc::clone(&pending),
            Arc::clone(&closed),
            outgoing.downgrade(),
            notify,
        ));

        let mut client = Self {
            outgoing,
            pending,
            closed,
            next_id: AtomicU64::new(1),
            child: tokio::sync::Mutex::new(child),
            user_agent: String::new(),
        };
        client.user_agent = client.handshake().await?;
        Ok((client, notifications))
    }

    async fn handshake(&self) -> Result<String, AgentError> {
        let params = json!({
            "clientInfo": { "name": "codex_auto_continue", "version": env!("CARGO_PKG_VERSION") },
            // 消息队列接口目前属于实验性接口，需要显式声明。
            "capabilities": { "experimentalApi": true },
        });
        let response: InitializeResponse = self.call(method::INITIALIZE, params).await?;
        self.send(json!({ "method": method::INITIALIZED }))?;
        Ok(response.user_agent)
    }

    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::Acquire)
    }

    /// 发送请求并等待答复。
    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Value,
    ) -> Result<T, AgentError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let (reply, response) = oneshot::channel();
        lock(&self.pending).insert(id, reply);
        // 先登记再检查：读取循环退出时会清空登记表，这样不会遗漏已断开的情况。
        if self.is_closed() {
            lock(&self.pending).remove(&id);
            return Err(disconnected());
        }
        self.send(json!({ "id": id, "method": method, "params": params }))?;
        let mut message = match timeout(CALL_TIMEOUT, response).await {
            Ok(result) => result.map_err(|_| disconnected())?,
            Err(_) => {
                lock(&self.pending).remove(&id);
                return Err(AgentError::Timeout(method.to_owned()));
            }
        };
        if let Some(error) = message.get("error") {
            let text = error.get("message").and_then(Value::as_str).unwrap_or("unknown error");
            // 部分错误会附带完整的方法清单，只保留开头。
            let message = text.chars().take(300).collect();
            return Err(AgentError::Rejected { method: method.to_owned(), message });
        }
        let result = message.get_mut("result").map(Value::take).unwrap_or_default();
        serde_json::from_value(result).map_err(|error| AgentError::Protocol {
            method: method.to_owned(),
            message: error.to_string(),
        })
    }

    fn send(&self, message: Value) -> Result<(), AgentError> {
        self.outgoing.send(message).map_err(|_| disconnected())
    }

    /// 关闭连接。先关闭标准输入让进程正常收尾并释放会话锁，超时后才强制结束。
    pub async fn close(self) {
        drop(self.outgoing);
        let mut child = self.child.into_inner();
        if timeout(CLOSE_TIMEOUT, child.wait()).await.is_err() {
            tracing::warn!("app-server 未能及时退出，强制结束");
            if let Err(error) = child.kill().await {
                tracing::warn!(%error, "结束 app-server 失败");
            }
        }
    }
}

async fn write_loop(mut stdin: ChildStdin, mut messages: mpsc::UnboundedReceiver<Value>) {
    while let Some(message) = messages.recv().await {
        let line = format!("{message}\n");
        if stdin.write_all(line.as_bytes()).await.is_err() || stdin.flush().await.is_err() {
            return;
        }
    }
}

async fn read_loop(
    stdout: ChildStdout,
    pending: Pending,
    closed: Arc<AtomicBool>,
    // 弱引用：读取循环不应阻止连接关闭。
    outgoing: mpsc::WeakUnboundedSender<Value>,
    notify: mpsc::UnboundedSender<Notification>,
) {
    let mut lines = BufReader::new(stdout).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(mut message) = serde_json::from_str::<Value>(&line) else {
            tracing::debug!("忽略无法解析的输出");
            continue;
        };
        let id = message.get("id").cloned();
        let method = message.get("method").and_then(Value::as_str).map(str::to_owned);
        match (id, method) {
            (Some(id), Some(method)) => {
                tracing::info!(%method, "自动拒绝需要用户参与的请求");
                if let Some(outgoing) = outgoing.upgrade() {
                    // 发送失败说明连接正在关闭，无需处理。
                    let _ = outgoing.send(unattended::reply(&id, &method));
                }
            }
            (Some(id), None) => {
                let waiter = id.as_u64().and_then(|id| lock(&pending).remove(&id));
                if let Some(waiter) = waiter {
                    let _ = waiter.send(message);
                }
            }
            (None, Some(method)) => {
                let params = message.get_mut("params").map(Value::take).unwrap_or_default();
                let _ = notify.send(Notification { method, params });
            }
            (None, None) => {}
        }
    }
    closed.store(true, Ordering::Release);
    // 丢弃所有等待者，使它们立即得到“连接已断开”，而不是等到超时。
    lock(&pending).clear();
}

fn lock(pending: &Pending) -> std::sync::MutexGuard<'_, HashMap<u64, oneshot::Sender<Value>>> {
    pending.lock().unwrap_or_else(PoisonError::into_inner)
}

fn disconnected() -> AgentError {
    AgentError::Unavailable("app-server connection closed".to_owned())
}
