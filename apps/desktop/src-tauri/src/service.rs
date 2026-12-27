//! 后台服务的启动与自启管理。

use std::time::Duration;

use cac_ipc::{IpcClient, Request};
use cac_platform::{Autostart, find_daemon, spawn_daemon};
use serde_json::Value;
use tokio::time::sleep;

use crate::commands::CommandError;

const POLL: Duration = Duration::from_millis(100);
const ATTEMPTS: u32 = 100;

/// 确保后台服务正在运行。
pub async fn ensure_running(client: &IpcClient) -> Result<(), CommandError> {
    if is_running(client).await {
        return Ok(());
    }
    // 同时启动多个实例也是安全的，单实例锁会使多余的进程立即退出。
    spawn_daemon(&find_daemon()?)?;
    wait_until(client, true).await
}

/// 切换开机自启。
pub async fn set_autostart(client: &IpcClient, enabled: bool) -> Result<(), CommandError> {
    if !enabled {
        return blocking(Autostart::disable).await;
    }
    let daemon = find_daemon()?;
    // 由系统管理的实例需要独占运行，先停止当前实例。
    if is_running(client).await {
        client.call::<Value>(&Request::Shutdown).await?;
        wait_until(client, false).await?;
    }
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

async fn wait_until(client: &IpcClient, running: bool) -> Result<(), CommandError> {
    for _ in 0..ATTEMPTS {
        if is_running(client).await == running {
            return Ok(());
        }
        sleep(POLL).await;
    }
    Err(CommandError::StartTimeout)
}

async fn is_running(client: &IpcClient) -> bool {
    client.call::<Value>(&Request::Status).await.is_ok()
}
