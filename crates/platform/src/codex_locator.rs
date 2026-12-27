//! 查找 Codex 可执行文件。
//!
//! 后台服务由系统启动时 PATH 往往只有最基本的几个目录，
//! 因此除 PATH 外还需要检查各种安装方式的常见位置。

use std::env;
use std::path::{Path, PathBuf};

use directories::BaseDirs;

#[cfg(windows)]
const EXECUTABLES: [&str; 2] = ["codex.exe", "codex.cmd"];
#[cfg(not(windows))]
const EXECUTABLES: [&str; 1] = ["codex"];

/// 按优先级查找：用户指定的路径、PATH、常见安装目录、桌面端自带的版本。
///
/// 用户指定了路径却不存在时返回 `None`，而不是悄悄改用其他版本。
pub fn find_codex(configured: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = configured {
        return path.is_file().then(|| path.to_owned());
    }
    let from_path = env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| env::split_paths(&paths).collect::<Vec<_>>());
    from_path
        .chain(install_dirs())
        .flat_map(|dir| EXECUTABLES.map(|name| dir.join(name)))
        .find(|path| path.is_file())
}

#[cfg(target_os = "macos")]
fn install_dirs() -> Vec<PathBuf> {
    let mut dirs = home_dirs(&[".local/bin", ".codex/packages/standalone/current/bin"]);
    dirs.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    // 桌面端改过名称，也调整过内部目录，这里同时兼容新旧布局。
    for app in ["ChatGPT.app", "Codex.app"] {
        for inner in ["codex-cli/bin", ""] {
            dirs.push(Path::new("/Applications").join(app).join("Contents/Resources").join(inner));
        }
    }
    dirs
}

#[cfg(target_os = "linux")]
fn install_dirs() -> Vec<PathBuf> {
    let mut dirs =
        home_dirs(&[".local/bin", ".codex/packages/standalone/current/bin", ".npm-global/bin"]);
    dirs.extend(
        ["/usr/local/bin", "/usr/bin", "/home/linuxbrew/.linuxbrew/bin"].map(PathBuf::from),
    );
    dirs
}

#[cfg(windows)]
fn install_dirs() -> Vec<PathBuf> {
    home_dirs(&[
        r".codex\packages\standalone\current\bin",
        r"AppData\Roaming\npm",
        // 官方安装脚本 install.ps1 的默认目录。
        r"AppData\Local\Programs\OpenAI\Codex\bin",
    ])
}

fn home_dirs(relative: &[&str]) -> Vec<PathBuf> {
    BaseDirs::new()
        .map(|base| relative.iter().map(|path| base.home_dir().join(path)).collect())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_configured_path_is_not_silently_replaced() {
        assert_eq!(find_codex(Some(Path::new("/definitely/not/here/codex"))), None);
    }
}
