//! 后台服务进程的查找、启动与单实例保证。

use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, io};

use thiserror::Error;

const DAEMON_NAME: &str = "codex-auto-continue-daemon";

#[derive(Debug, Error)]
pub enum LaunchError {
    #[error("the background service executable {0} was not found next to this program")]
    NotFound(String),
    #[error("the background service is already running")]
    AlreadyRunning,
    #[error("cannot start the background service: {0}")]
    Io(#[from] io::Error),
}

/// 在当前程序所在目录查找后台服务，三个程序总是一起分发。
pub fn find_daemon() -> Result<PathBuf, LaunchError> {
    let name = format!("{DAEMON_NAME}{}", env::consts::EXE_SUFFIX);
    // 命令行程序可能是通过符号链接调用的，需要先还原真实位置。
    let current = env::current_exe()?.canonicalize()?;
    current
        .parent()
        .map(|dir| dir.join(&name))
        .filter(|path| path.is_file())
        .ok_or(LaunchError::NotFound(name))
}

/// 启动后台服务，使其脱离当前进程独立运行。
pub fn spawn_daemon(program: &Path) -> Result<(), LaunchError> {
    let mut command = Command::new(program);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    detach(&mut command);
    command.spawn()?;
    Ok(())
}

/// 放入独立的进程组，避免在终端按 Ctrl+C 时被一并终止。
#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    command.process_group(0);
}

/// 不显示控制台窗口，并脱离父进程的控制台与进程组。
#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    command.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
}

/// 单实例锁。持有期间其他实例无法启动，进程退出后由系统自动释放。
#[derive(Debug)]
pub struct SingleInstance {
    _file: File,
}

impl SingleInstance {
    pub fn acquire(path: &Path) -> Result<Self, LaunchError> {
        let file = OpenOptions::new().create(true).truncate(false).write(true).open(path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(LaunchError::AlreadyRunning),
            Err(TryLockError::Error(error)) => Err(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_instance_is_refused_until_the_first_exits() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("daemon.lock");
        let first = SingleInstance::acquire(&path).unwrap();
        assert!(matches!(SingleInstance::acquire(&path), Err(LaunchError::AlreadyRunning)));
        drop(first);
        // 同时运行的其他测试会创建子进程，子进程在执行新程序之前短暂持有继承来的锁，因此允许稍等。
        let released = (0..100).any(|_| {
            std::thread::sleep(std::time::Duration::from_millis(20));
            SingleInstance::acquire(&path).is_ok()
        });
        assert!(released);
    }
}
