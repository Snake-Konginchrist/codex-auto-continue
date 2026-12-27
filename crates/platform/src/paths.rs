//! 应用数据的存放位置。

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use directories::ProjectDirs;
use thiserror::Error;

/// 用于覆盖全部数据目录的环境变量，便于测试与便携使用。
const HOME_OVERRIDE: &str = "CODEX_AUTO_CONTINUE_HOME";

#[derive(Debug, Error)]
pub enum PathError {
    #[error("cannot determine the home directory")]
    NoHome,
    #[error("cannot create {path}: {source}")]
    Create { path: PathBuf, source: io::Error },
}

/// 各类文件的路径。
#[derive(Debug, Clone)]
pub struct AppPaths {
    root: PathBuf,
}

impl AppPaths {
    /// 确定数据目录并确保它存在，且只有当前用户可以访问。
    pub fn resolve() -> Result<Self, PathError> {
        let root = match env::var_os(HOME_OVERRIDE) {
            Some(path) => PathBuf::from(path),
            None => ProjectDirs::from("", "", "codex-auto-continue")
                .ok_or(PathError::NoHome)?
                .data_local_dir()
                .to_owned(),
        };
        Self::at(root)
    }

    /// 使用指定的数据目录。
    pub fn at(root: PathBuf) -> Result<Self, PathError> {
        let create = |source| PathError::Create { path: root.clone(), source };
        fs::create_dir_all(&root).map_err(create)?;
        restrict_access(&root).map_err(create)?;
        Ok(Self { root })
    }

    pub fn config_file(&self) -> PathBuf {
        self.root.join("config.toml")
    }

    pub fn database(&self) -> PathBuf {
        self.root.join("tasks.db")
    }

    /// IPC 端点。类 Unix 系统直接使用该路径，Windows 由它推导管道名称。
    pub fn ipc_endpoint(&self) -> PathBuf {
        self.root.join("daemon.sock")
    }

    pub fn lock_file(&self) -> PathBuf {
        self.root.join("daemon.lock")
    }

    pub fn log_file(&self) -> PathBuf {
        self.root.join("daemon.log")
    }
}

/// 数据目录包含会话标题和 IPC 套接字，必须禁止其他用户访问。
#[cfg(unix)]
fn restrict_access(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

/// Windows 的用户目录默认只有本人和管理员可以访问，无需额外处理。
#[cfg(windows)]
fn restrict_access(_path: &Path) -> io::Result<()> {
    Ok(())
}
