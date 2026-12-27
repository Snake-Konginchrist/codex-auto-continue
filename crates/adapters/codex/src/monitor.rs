//! 监视连接：一条长期保持的 app-server 连接，只用于读取状态和操作消息队列。
//!
//! 它从不加载会话，因此不占用任何会话的写锁，随时可以关闭重建。

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::SystemTime;

use cac_domain::AgentError;
use tokio::sync::Mutex;

use crate::rpc::{CodexCommand, RpcClient};

/// 查找 Codex 可执行文件的函数。每次都重新查找，以适应升级和配置变更。
type Locator = Box<dyn Fn() -> Option<CodexCommand> + Send + Sync>;

/// 用于判断可执行文件是否已被替换。
///
/// 官方安装方式升级后，符号链接会指向新的目录；桌面端则在原位置替换文件。
/// npm 会把修改时间固定为同一个值，因此还需要比较创建时间。
#[derive(Debug, PartialEq, Eq)]
struct ProgramIdentity {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
}

impl ProgramIdentity {
    fn read(program: &Path) -> Option<Self> {
        let path = program.canonicalize().ok()?;
        let metadata = path.metadata().ok()?;
        Some(Self {
            path,
            size: metadata.len(),
            modified: metadata.modified().ok(),
            created: metadata.created().ok(),
        })
    }
}

struct Connected {
    rpc: Arc<RpcClient>,
    program: Option<ProgramIdentity>,
}

pub(crate) struct MonitorConnection {
    locate: Locator,
    /// 建立连接期间持有锁，避免并发的请求各自启动一个进程。
    current: Mutex<Option<Connected>>,
}

impl MonitorConnection {
    pub fn new(locate: impl Fn() -> Option<CodexCommand> + Send + Sync + 'static) -> Self {
        Self { locate: Box::new(locate), current: Mutex::new(None) }
    }

    pub fn command(&self) -> Result<CodexCommand, AgentError> {
        (self.locate)().ok_or_else(|| {
            AgentError::Unavailable(
                "codex executable not found; install Codex or set codex_path".to_owned(),
            )
        })
    }

    /// 取得连接，断开时自动重连。
    pub async fn get(&self) -> Result<Arc<RpcClient>, AgentError> {
        let mut current = self.current.lock().await;
        if let Some(connected) = current.as_ref().filter(|connected| !connected.rpc.is_closed()) {
            return Ok(Arc::clone(&connected.rpc));
        }
        let connected = self.connect().await?;
        let rpc = Arc::clone(&connected.rpc);
        *current = Some(connected);
        Ok(rpc)
    }

    /// Codex 更新后换用新版本，否则读取状态的一直是旧进程。
    ///
    /// 更新可能正在进行：找不到程序或新程序无法启动时保留原有连接，下次再试。
    /// 每轮扫描只调用一次，因此反复失败也不会频繁启动进程。
    pub async fn renew_if_updated(&self) {
        let mut current = self.current.lock().await;
        let Some(connected) = current.as_ref().filter(|connected| !connected.rpc.is_closed())
        else {
            return;
        };
        let Some(command) = (self.locate)() else { return };
        let program = ProgramIdentity::read(&command.program);
        if program.is_none() || program == connected.program {
            return;
        }
        match self.connect().await {
            Ok(renewed) => {
                tracing::info!(user_agent = renewed.rpc.user_agent(), "Codex 已更新，重新连接");
                // 其他请求可能仍在使用旧连接，它会在最后一个使用者结束后关闭。
                *current = Some(renewed);
            }
            Err(error) => tracing::warn!(%error, "无法启动更新后的 Codex，暂时沿用原有连接"),
        }
    }

    pub async fn close(&self) {
        let connected = self.current.lock().await.take();
        if let Some(rpc) = connected.and_then(|connected| Arc::into_inner(connected.rpc)) {
            rpc.close().await;
        }
    }

    async fn connect(&self) -> Result<Connected, AgentError> {
        let command = self.command()?;
        // 先记录再启动：若恰好在两者之间更新，下次检查会发现不一致并再次重连。
        let program = ProgramIdentity::read(&command.program);
        // 监视连接不加载会话，通知没有用处，直接丢弃接收端。
        let (rpc, _) = RpcClient::connect(&command).await?;
        Ok(Connected { rpc: Arc::new(rpc), program })
    }
}
