//! 系统通知。

/// 桌面应用的标识，与 `tauri.conf.json` 中的 `identifier` 一致。
#[cfg(any(target_os = "macos", windows))]
const APP_ID: &str = "io.github.snake-konginchrist.codex-auto-continue.desktop";

/// 显示一条系统通知。调用可能阻塞，不要在异步任务中直接使用。
pub fn show_notification(title: &str, body: &str) -> Result<(), String> {
    let mut notification = notify_rust::Notification::new();
    notification.summary(title).body(body).appname("Codex Auto Continue");
    // 后台服务不是应用包，借用桌面应用的标识才能显示正确的名称与图标。
    // 只能设置一次，再次设置会返回错误；应用没有安装时改用系统默认的名称。
    #[cfg(target_os = "macos")]
    let _ = notify_rust::set_application(APP_ID);
    // 标识由安装程序写入开始菜单的快捷方式，未安装时系统不会显示通知。
    #[cfg(windows)]
    notification.app_id(APP_ID);
    notification.show().map(drop).map_err(|error| error.to_string())
}
