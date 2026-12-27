//! 操作系统适配：路径、可执行文件查找、开机自启与后台进程启动。
//!
//! 系统差异只允许出现在本 crate 中，其余模块通过这里的接口使用。

mod autostart;
mod codex_locator;
mod launcher;
mod paths;

pub use autostart::{Autostart, AutostartError};
pub use codex_locator::find_codex;
pub use launcher::{LaunchError, SingleInstance, find_daemon, spawn_daemon};
pub use paths::{AppPaths, PathError};
