//! Linux：通过 systemd 用户服务实现。

use std::fs;
use std::path::{Path, PathBuf};

use directories::BaseDirs;

use super::{AutostartError, run};

const UNIT: &str = "codex-auto-continue.service";

pub(super) fn enable(daemon: &Path) -> Result<(), AutostartError> {
    let path = unit_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, render(daemon))?;
    run("systemctl", &["--user", "daemon-reload"])?;
    run("systemctl", &["--user", "enable", "--now", UNIT])
}

pub(super) fn disable() -> Result<(), AutostartError> {
    let path = unit_path()?;
    if !path.exists() {
        return Ok(());
    }
    run("systemctl", &["--user", "disable", "--now", UNIT])?;
    fs::remove_file(path)?;
    run("systemctl", &["--user", "daemon-reload"])
}

pub(super) fn is_enabled() -> Result<bool, AutostartError> {
    Ok(unit_path()?.exists())
}

fn unit_path() -> Result<PathBuf, AutostartError> {
    let base = BaseDirs::new().ok_or(AutostartError::NoHome)?;
    Ok(base.config_dir().join("systemd/user").join(UNIT))
}

/// 路径需要加引号，并转义 systemd 的特殊字符。
fn render(daemon: &Path) -> String {
    let program = daemon
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('%', "%%")
        .replace('$', "$$");
    format!(
        "[Unit]\n\
         Description=Codex Auto Continue background service\n\n\
         [Service]\n\
         ExecStart=\"{program}\"\n\
         Restart=on-failure\n\
         RestartSec=10\n\n\
         [Install]\n\
         WantedBy=default.target\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_characters_in_the_path_are_escaped() {
        assert!(render(Path::new("/opt/100% me/daemon")).contains("\"/opt/100%% me/daemon\""));
    }
}
