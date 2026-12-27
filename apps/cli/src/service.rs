//! 后台服务的启动、停止与自启管理。

use std::time::Duration;

use cac_ipc::{IpcClient, IpcError, Request, StatusReply};
use cac_platform::{AppPaths, Autostart, find_daemon, spawn_daemon};
use serde_json::Value;
use tokio::time::sleep;

use crate::CliError;
use crate::args::AutostartCommand;

const POLL: Duration = Duration::from_millis(100);
/// 首次启动需要创建数据库，因此等待时间略长。
const START_ATTEMPTS: u32 = 100;
/// 停止时需要等待正在执行的 Codex 进程正常退出。
const STOP_ATTEMPTS: u32 = 300;

pub async fn start(client: &IpcClient, paths: &AppPaths) -> Result<(), CliError> {
    if is_running(client).await {
        println!("The background service is already running.");
        return Ok(());
    }
    spawn_daemon(&find_daemon()?)?;
    for _ in 0..START_ATTEMPTS {
        if is_running(client).await {
            println!("The background service has started.");
            return Ok(());
        }
        sleep(POLL).await;
    }
    Err(CliError::StartTimeout(paths.log_file().display().to_string()))
}

pub async fn stop(client: &IpcClient) -> Result<(), CliError> {
    client.call::<Value>(&Request::Shutdown).await?;
    for _ in 0..STOP_ATTEMPTS {
        if !is_running(client).await {
            println!("The background service has stopped.");
            return Ok(());
        }
        sleep(POLL).await;
    }
    Err(IpcError::Timeout.into())
}

pub async fn autostart(command: AutostartCommand, client: &IpcClient) -> Result<(), CliError> {
    match command {
        AutostartCommand::Enable => {
            // 交由系统管理的实例需要独占运行，先停止手动启动的实例。
            if is_running(client).await {
                stop(client).await?;
            }
            Autostart::enable(&find_daemon()?)?;
            println!("The background service now starts at login.");
        }
        AutostartCommand::Disable => {
            Autostart::disable()?;
            println!("The background service no longer starts at login.");
        }
        AutostartCommand::Status => {
            println!("{}", if Autostart::is_enabled()? { "enabled" } else { "disabled" });
        }
    }
    Ok(())
}

async fn is_running(client: &IpcClient) -> bool {
    client.call::<StatusReply>(&Request::Status).await.is_ok()
}
