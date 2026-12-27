//! 窗口与系统托盘。

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, RunEvent, Window, WindowEvent, Wry};

const MAIN_WINDOW: &str = "main";
const MENU_OPEN: &str = "open";
const MENU_QUIT: &str = "quit";

/// 托盘菜单项。保留它们以便切换语言时修改文案。
pub struct TrayMenu {
    open: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

impl TrayMenu {
    pub fn set_labels(&self, open: &str, quit: &str) -> tauri::Result<()> {
        self.open.set_text(open)?;
        self.quit.set_text(quit)
    }
}

/// 创建托盘图标。退出只关闭本窗口程序，后台服务继续运行。
pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, MENU_OPEN, "Open Codex Auto Continue", true, None::<&str>)?;
    let quit = MenuItem::with_id(
        app,
        MENU_QUIT,
        "Quit (keep resuming in background)",
        true,
        None::<&str>,
    )?;
    let mut tray = TrayIconBuilder::new()
        .menu(&Menu::with_items(app, &[&open, &quit])?)
        .tooltip("Codex Auto Continue")
        .on_menu_event(|app, event| match event.id().as_ref() {
            MENU_OPEN => show_main(app),
            MENU_QUIT => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    app.manage(TrayMenu { open, quit });
    Ok(())
}

/// 关闭窗口时隐藏到托盘，便于随时再次查看。
pub fn hide_on_close(window: &Window, event: &WindowEvent) {
    if let WindowEvent::CloseRequested { api, .. } = event
        && window.hide().is_ok()
    {
        api.prevent_close();
    }
}

/// macOS 上点击程序坞图标时重新显示窗口，其他系统没有对应的事件。
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
pub fn show_on_reopen(app: &AppHandle, event: RunEvent) {
    #[cfg(target_os = "macos")]
    if let RunEvent::Reopen { .. } = event {
        show_main(app);
    }
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        // 显示失败时没有更好的处理方式，用户可以再次点击。
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
