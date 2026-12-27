//! macOS：通过 LaunchAgent 实现。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use directories::BaseDirs;

use super::{AutostartError, run};

const LABEL: &str = "io.github.snake-konginchrist.codex-auto-continue";

pub(super) fn enable(daemon: &Path) -> Result<(), AutostartError> {
    let path = plist_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    // 重复加载同名服务会失败，先卸载旧的；首次登记时卸载失败属正常情况。
    let _ = unload();
    fs::write(&path, render(daemon))?;
    run("launchctl", &["bootstrap", &domain()?, &path.to_string_lossy()])
}

pub(super) fn disable() -> Result<(), AutostartError> {
    let path = plist_path()?;
    if !path.exists() {
        return Ok(());
    }
    let _ = unload();
    Ok(fs::remove_file(path)?)
}

pub(super) fn is_enabled() -> Result<bool, AutostartError> {
    Ok(plist_path()?.exists())
}

fn unload() -> Result<(), AutostartError> {
    run("launchctl", &["bootout", &format!("{}/{LABEL}", domain()?)])
}

/// 当前用户的图形会话域，例如 `gui/501`。
fn domain() -> Result<String, AutostartError> {
    let output = Command::new("id").arg("-u").output()?;
    Ok(format!("gui/{}", String::from_utf8_lossy(&output.stdout).trim()))
}

fn plist_path() -> Result<PathBuf, AutostartError> {
    let base = BaseDirs::new().ok_or(AutostartError::NoHome)?;
    Ok(base.home_dir().join("Library/LaunchAgents").join(format!("{LABEL}.plist")))
}

/// 仅在异常退出时重启，用户主动停止后不会被重新拉起。
fn render(daemon: &Path) -> String {
    let program = escape(&daemon.to_string_lossy());
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{program}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
    </dict>
    <key>ProcessType</key>
    <string>Background</string>
</dict>
</plist>
"#
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn special_characters_in_the_path_are_escaped() {
        let plist = render(Path::new("/Apps/R&D <beta>/daemon"));
        assert!(plist.contains("<string>/Apps/R&amp;D &lt;beta&gt;/daemon</string>"));
    }
}
