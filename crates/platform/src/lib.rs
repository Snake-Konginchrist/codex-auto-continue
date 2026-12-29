//! 操作系统适配：路径、可执行文件查找、开机自启、后台进程启动、系统通知与防止睡眠。
//!
//! 系统差异只允许出现在本 crate 中，其余模块通过这里的接口使用。

mod autostart;
mod codex_locator;
mod launcher;
mod notification;
mod paths;
mod relaunch;
mod wake_lock;

pub use autostart::{Autostart, AutostartError};
pub use codex_locator::find_codex;
pub use launcher::{LaunchError, SingleInstance, find_daemon, spawn_daemon};
pub use notification::show_notification;
pub use paths::{AppPaths, PathError};
pub use relaunch::relaunch_after_exit;
pub use wake_lock::SleepBlocker;
