//! 后台服务的启动、停止与自启管理。

use std::time::Duration;

use cac_ipc::{IpcClient, Request, StatusReply};
use cac_platform::{Autostart, find_daemon, spawn_daemon};
use serde_json::Value;
use tokio::time::sleep;

use crate::commands::CommandError;

const POLL: Duration = Duration::from_millis(100);
const ATTEMPTS: u32 = 100;
/// 每等待这么多次仍未就绪，就再启动一次。
const RESPAWN_EVERY: u32 = 10;

/// 确保与本应用版本相同的后台服务正在运行。
///
/// 应用更新后，旧版服务可能仍在运行，需要换成新版；服务启动后会接着跟踪未完成的任务。
pub async fn ensure_running(client: &IpcClient) -> Result<(), CommandError> {
    match running_version(client).await {
        Some(version) if version == env!("CARGO_PKG_VERSION") => return Ok(()),
        Some(_) => stop(client).await?,
        None => {}
    }
    let daemon = find_daemon()?;
    for attempt in 0..ATTEMPTS {
        // 旧服务停止监听后还需要片刻才会释放单实例锁，此时新进程会直接退出，因此需要重试。
        // 同时启动多个实例是安全的，多余的进程会因单实例锁立即退出。
        if attempt % RESPAWN_EVERY == 0 {
            spawn_daemon(&daemon)?;
        }
        if running_version(client).await.is_some() {
            return Ok(());
        }
        sleep(POLL).await;
    }
    Err(CommandError::StartTimeout)
}

/// 停止后台服务并等待其退出，没有运行时直接返回。
pub async fn stop(client: &IpcClient) -> Result<(), CommandError> {
    if running_version(client).await.is_none() {
        return Ok(());
    }
    client.call::<Value>(&Request::Shutdown).await?;
    for _ in 0..ATTEMPTS {
        if running_version(client).await.is_none() {
            return Ok(());
        }
        sleep(POLL).await;
    }
    Err(CommandError::StopTimeout)
}

/// 切换开机自启。
pub async fn set_autostart(client: &IpcClient, enabled: bool) -> Result<(), CommandError> {
    if !enabled {
        return blocking(Autostart::disable).await;
    }
    let daemon = find_daemon()?;
    // 由系统管理的实例需要独占运行，先停止当前实例。
    stop(client).await?;
    blocking(move || Autostart::enable(&daemon)).await
}

/// 在独立线程中执行会等待系统命令的操作，避免阻塞界面。
pub async fn blocking<T, E>(
    work: impl FnOnce() -> Result<T, E> + Send + 'static,
) -> Result<T, CommandError>
where
    T: Send + 'static,
    E: Into<CommandError> + Send + 'static,
{
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|_| CommandError::Cancelled)?
        .map_err(Into::into)
}

/// 正在运行的服务的版本，没有运行时为空。
async fn running_version(client: &IpcClient) -> Option<String> {
    client.call::<StatusReply>(&Request::Status).await.ok().map(|status| status.version)
}
