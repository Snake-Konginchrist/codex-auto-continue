//! 配置管理：以 TOML 文件读写用户设置。

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use cac_domain::{DomainError, Settings};
use thiserror::Error;

/// 0.1.0 中的会话数量上限，现在总是列出全部会话。
const OBSOLETE: [&str; 1] = ["discovery_limit"];

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("cannot access {path}: {source}")]
    Io { path: PathBuf, source: io::Error },
    #[error("cannot parse {path}: {message}")]
    Parse { path: PathBuf, message: String },
    #[error(transparent)]
    Invalid(#[from] DomainError),
}

/// 读取设置。文件不存在时使用默认值；内容有误时返回错误，不会悄悄忽略用户的配置。
pub fn load(path: &Path) -> Result<Settings, ConfigError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Settings::default()),
        Err(source) => return Err(ConfigError::Io { path: path.to_owned(), source }),
    };
    let settings = parse(&text).map_err(|error| ConfigError::Parse {
        path: path.to_owned(),
        message: error.to_string(),
    })?;
    settings.validate()?;
    Ok(settings)
}

/// 已取消的设置项仍可能存在于旧的配置文件中，忽略它们，否则升级后服务无法启动。
fn parse(text: &str) -> Result<Settings, toml::de::Error> {
    let mut table: toml::Table = toml::from_str(text)?;
    for name in OBSOLETE {
        table.remove(name);
    }
    table.try_into()
}

/// 保存设置。先写临时文件再替换，避免中途断电留下残缺的配置。
pub fn save(path: &Path, settings: &Settings) -> Result<(), ConfigError> {
    settings.validate()?;
    let text = toml::to_string_pretty(settings).map_err(|error| ConfigError::Parse {
        path: path.to_owned(),
        message: error.to_string(),
    })?;
    let temporary = path.with_extension("toml.tmp");
    let io_error = |source| ConfigError::Io { path: path.to_owned(), source };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io_error)?;
    }
    fs::write(&temporary, text).map_err(io_error)?;
    restrict(&temporary).map_err(io_error)?;
    fs::rename(&temporary, path).map_err(io_error)
}

/// 推送地址中含有密钥，因此只允许当前用户读取。Windows 的用户目录本来就不对其他用户开放。
#[cfg(unix)]
fn restrict(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))
}

#[cfg(not(unix))]
fn restrict(_: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_yields_defaults_and_saved_values_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.toml");
        assert_eq!(load(&path).unwrap(), Settings::default());
        let settings = Settings {
            max_concurrent: 5,
            active_hours: Some("22:00-08:00".parse().unwrap()),
            push_url: Some("https://example.com/key".into()),
            ..Settings::default()
        };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path).unwrap(), settings);
    }

    #[test]
    fn accepts_files_written_by_older_versions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, "discovery_limit = 100\nmax_concurrent = 3").unwrap();
        assert_eq!(load(&path).unwrap().max_concurrent, 3);
    }

    #[test]
    fn rejects_typos_and_invalid_values() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, "max_concurent = 3").unwrap();
        assert!(matches!(load(&path), Err(ConfigError::Parse { .. })));
        fs::write(&path, "max_concurrent = 0").unwrap();
        assert!(matches!(load(&path), Err(ConfigError::Invalid(_))));
    }
}
