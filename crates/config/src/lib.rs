//! 配置管理：以 TOML 文件读写用户设置。

use std::fs;
use std::io::{self, ErrorKind};
use std::path::{Path, PathBuf};

use cac_domain::{DomainError, Settings};
use thiserror::Error;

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
    let settings: Settings = toml::from_str(&text).map_err(|error| ConfigError::Parse {
        path: path.to_owned(),
        message: error.to_string(),
    })?;
    settings.validate()?;
    Ok(settings)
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
    fs::rename(&temporary, path).map_err(io_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_yields_defaults_and_saved_values_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested").join("config.toml");
        assert_eq!(load(&path).unwrap(), Settings::default());
        let settings = Settings { max_concurrent: 5, ..Settings::default() };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path).unwrap(), settings);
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
