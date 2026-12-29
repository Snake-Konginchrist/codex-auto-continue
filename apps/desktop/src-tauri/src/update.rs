//! 应用自身的更新。更新包必须通过内置公钥的签名校验才会安装。

use std::sync::{Mutex, PoisonError};

use cac_ipc::IpcClient;
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::commands::CommandError;
use crate::service;

/// 最近一次检查发现、尚未安装的更新。临界区内没有异步操作，因此使用同步锁。
#[derive(Default)]
pub struct PendingUpdate(Mutex<Option<Update>>);

#[derive(Serialize)]
pub struct UpdateInfo {
    version: String,
}

/// 查询是否有新版本，没有时返回空。
#[tauri::command]
pub async fn check_update(
    app: AppHandle,
    pending: State<'_, PendingUpdate>,
) -> Result<Option<UpdateInfo>, CommandError> {
    let update = app.updater()?.check().await?;
    let info = update.as_ref().map(|update| UpdateInfo { version: update.version.clone() });
    *pending.0.lock().unwrap_or_else(PoisonError::into_inner) = update;
    Ok(info)
}

/// 下载并安装更新，然后重新启动应用。
///
/// Windows 不允许覆盖正在运行的程序，所以安装前必须停止后台服务。下载放在停止之前，
/// 使服务中断的时间尽量短；重启后界面会启动新版服务，由它接着跟踪未完成的任务。
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    client: State<'_, IpcClient>,
    pending: State<'_, PendingUpdate>,
) -> Result<(), CommandError> {
    let update = pending.0.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let update = update.ok_or(CommandError::NoUpdate)?;
    let package = update.download(|_, _| {}, || {}).await?;

    service::stop(&client).await?;
    if let Err(error) = service::blocking(move || update.install(package)).await {
        // 安装失败时旧版仍然可用，恢复后台服务以免任务无人处理。
        service::ensure_running(&client).await?;
        return Err(error);
    }
    // 无法安排重新打开时，退回到框架自带的方式。
    match cac_platform::relaunch_after_exit() {
        Ok(true) => app.exit(0),
        Ok(false) => app.restart(),
        Err(error) => {
            eprintln!("cannot schedule the relaunch: {error}");
            app.restart();
        }
    }
    Ok(())
}
