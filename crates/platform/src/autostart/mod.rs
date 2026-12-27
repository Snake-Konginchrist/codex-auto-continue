//! 开机自启：让后台服务在用户登录后自动运行。
//!
//! 三个系统的机制完全不同，但都只作用于当前用户，不需要管理员权限：
//! macOS 使用 launchd，Linux 使用 systemd 用户服务，Windows 使用任务计划程序。

#[cfg(target_os = "macos")]
#[path = "launchd.rs"]
mod backend;
#[cfg(target_os = "linux")]
#[path = "systemd.rs"]
mod backend;
#[cfg(windows)]
#[path = "task_scheduler.rs"]
mod backend;

use std::io;
use std::path::Path;
use std::process::{Command, Stdio};

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AutostartError {
    #[error("cannot determine the home directory")]
    NoHome,
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("{command} failed: {message}")]
    Command { command: String, message: String },
}

/// 开机自启的管理接口。
pub struct Autostart;

impl Autostart {
    /// 登记并立即启动后台服务。重复调用会更新程序路径。
    pub fn enable(daemon: &Path) -> Result<(), AutostartError> {
        backend::enable(daemon)
    }

    /// 停止并取消登记。未登记时不视为错误。
    pub fn disable() -> Result<(), AutostartError> {
        backend::disable()
    }

    pub fn is_enabled() -> Result<bool, AutostartError> {
        backend::is_enabled()
    }
}

/// 执行系统命令，失败时带上其错误输出。
fn run(program: &str, args: &[&str]) -> Result<(), AutostartError> {
    let output = Command::new(program).args(args).stdin(Stdio::null()).output()?;
    if output.status.success() {
        return Ok(());
    }
    Err(AutostartError::Command {
        command: program.to_owned(),
        message: String::from_utf8_lossy(&output.stderr).trim().to_owned(),
    })
}
