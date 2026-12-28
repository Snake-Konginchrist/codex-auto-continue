//! 判断磁盘上的文件是否已被替换，用于发现 Codex 更新与切换账号。

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::rpc::CodexCommand;

/// 文件的身份。只读取属性，不读取内容。
///
/// 官方安装方式升级后，符号链接会指向新的目录；桌面端则在原位置替换文件。
/// npm 会把修改时间固定为同一个值，因此还需要比较创建时间。
#[derive(Debug, PartialEq, Eq, Hash)]
pub(crate) struct FileIdentity {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
    created: Option<SystemTime>,
}

impl FileIdentity {
    pub fn read(path: &Path) -> Option<Self> {
        let path = path.canonicalize().ok()?;
        let metadata = path.metadata().ok()?;
        Some(Self {
            path,
            size: metadata.len(),
            modified: metadata.modified().ok(),
            created: metadata.created().ok(),
        })
    }

    pub fn marker(&self) -> u64 {
        let mut hasher = DefaultHasher::new();
        self.hash(&mut hasher);
        hasher.finish()
    }
}

/// 当前登录凭据文件的身份。
///
/// app-server 只在启动时读取一次凭据，切换账号后必须重新连接，否则一直返回旧账号的额度。
/// 用户把凭据改存到系统钥匙串时没有该文件，此时无法及时发现切换。
pub(crate) fn account(command: &CodexCommand) -> Option<FileIdentity> {
    let configured = command.env.iter().find(|(name, _)| name == "CODEX_HOME");
    let home = configured
        .map(|(_, value)| PathBuf::from(value))
        .or_else(|| std::env::var_os("CODEX_HOME").map(PathBuf::from))
        .or_else(|| std::env::home_dir().map(|home| home.join(".codex")))?;
    FileIdentity::read(&home.join("auth.json"))
}
