//! 桌面端入口。它只是后台服务的图形客户端，关闭后不影响任务恢复。

// 发布版本在 Windows 上不显示控制台窗口。
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod service;
mod update;
mod window;

use cac_ipc::IpcClient;
use cac_platform::AppPaths;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths = AppPaths::resolve()?;
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(update::PendingUpdate::default())
        .manage(IpcClient::new(paths.ipc_endpoint()))
        .setup(|app| Ok(window::create_tray(app.handle())?))
        .on_window_event(window::hide_on_close)
        .invoke_handler(tauri::generate_handler![
            commands::call_service,
            commands::start_service,
            commands::get_autostart,
            commands::set_autostart,
            commands::set_tray_labels,
            commands::show_notification,
            update::check_update,
            update::install_update,
        ])
        .build(tauri::generate_context!())?
        .run(window::show_on_reopen);
    Ok(())
}
