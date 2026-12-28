//! 供前端调用的命令。

use cac_ipc::{IpcClient, IpcError, Request};
use cac_platform::{Autostart, AutostartError, LaunchError};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use serde_json::Value;
use tauri::State;
use thiserror::Error;

use crate::service;
use crate::window::TrayMenu;

#[derive(Debug, Error)]
pub enum CommandError {
    #[error(transparent)]
    Ipc(#[from] IpcError),
    #[error(transparent)]
    Launch(#[from] LaunchError),
    #[error(transparent)]
    Autostart(#[from] AutostartError),
    #[error("the background service did not start")]
    StartTimeout,
    #[error(transparent)]
    Tray(#[from] tauri::Error),
    #[error(transparent)]
    Update(#[from] tauri_plugin_updater::Error),
    #[error("there is no update to install")]
    NoUpdate,
    #[error("the background service did not stop")]
    StopTimeout,
    #[error("cannot show a notification: {0}")]
    Notification(String),
    #[error("the operation was cancelled")]
    Cancelled,
}

/// 前端需要区分“服务未运行”与其他错误，因此附带类别。
impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let not_running = matches!(self, Self::Ipc(IpcError::NotRunning));
        let mut state = serializer.serialize_struct("CommandError", 2)?;
        state.serialize_field("kind", if not_running { "not_running" } else { "failed" })?;
        state.serialize_field("message", &self.to_string())?;
        state.end()
    }
}

/// 转发请求给后台服务。请求经过类型校验，前端无法发送协议以外的内容。
#[tauri::command]
pub async fn call_service(
    client: State<'_, IpcClient>,
    request: Request,
) -> Result<Value, CommandError> {
    Ok(client.call(&request).await?)
}

#[tauri::command]
pub async fn start_service(client: State<'_, IpcClient>) -> Result<(), CommandError> {
    service::ensure_running(&client).await
}

#[tauri::command]
pub async fn get_autostart() -> Result<bool, CommandError> {
    service::blocking(Autostart::is_enabled).await
}

#[tauri::command]
pub async fn set_autostart(
    client: State<'_, IpcClient>,
    enabled: bool,
) -> Result<(), CommandError> {
    service::set_autostart(&client, enabled).await
}

/// 托盘菜单在界面加载之前就已创建，界面确定语言后再更新文案。
#[tauri::command]
pub async fn set_tray_labels(
    menu: State<'_, TrayMenu>,
    open: String,
    quit: String,
) -> Result<(), CommandError> {
    Ok(menu.set_labels(&open, &quit)?)
}

#[tauri::command]
pub async fn show_notification(title: String, body: String) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || cac_platform::show_notification(&title, &body))
        .await?
        .map_err(CommandError::Notification)
}
