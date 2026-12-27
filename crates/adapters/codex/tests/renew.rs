//! Codex 更新后的重新连接，使用脚本模拟不同版本的 app-server。
#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};

use cac_adapter_codex::{CodexClient, CodexCommand};
use cac_domain::AgentClient;
use tempfile::TempDir;

/// 对任何请求都返回同一个结果，其中包含握手和列出会话所需的字段。
const SERVER: &str = r#"#!/bin/sh
while read -r line; do
  id=$(printf '%s' "$line" | sed -n 's/.*"id":\([0-9]*\).*/\1/p')
  [ -n "$id" ] && echo "{\"id\":$id,\"result\":{\"userAgent\":\"cac/VERSION (test)\",\"data\":[]}}"
done
"#;

/// 与官方安装方式相同：固定位置的符号链接指向某个版本的目录。
struct Install {
    dir: TempDir,
}

impl Install {
    fn new() -> Self {
        Self { dir: tempfile::tempdir().unwrap() }
    }

    fn link(&self) -> PathBuf {
        self.dir.path().join("codex")
    }

    fn release(&self, version: &str, script: &str) -> PathBuf {
        let path = self.dir.path().join(version);
        fs::write(&path, script.replace("VERSION", version)).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    fn select(&self, release: &Path) {
        let _ = fs::remove_file(self.link());
        symlink(release, self.link()).unwrap();
    }

    fn client(&self) -> CodexClient {
        let program = self.link();
        CodexClient::new(move || {
            program.is_file().then(|| CodexCommand { program: program.clone(), env: Vec::new() })
        })
    }
}

/// 执行一轮扫描，返回之后报告的版本。
async fn version_after_scan(client: &CodexClient) -> String {
    client.list_sessions(1).await.unwrap();
    client.version().await.unwrap()
}

#[tokio::test]
async fn reconnects_after_codex_is_updated() {
    let install = Install::new();
    install.select(&install.release("1.0.0", SERVER));
    let client = install.client();
    assert_eq!(version_after_scan(&client).await, "1.0.0");

    install.select(&install.release("2.0.0", SERVER));
    assert_eq!(version_after_scan(&client).await, "2.0.0");

    // 在原位置替换文件，路径不变。
    let staged = install.release("3.0.0", SERVER);
    fs::rename(staged, install.dir.path().join("2.0.0")).unwrap();
    assert_eq!(version_after_scan(&client).await, "3.0.0");
    client.shutdown().await;
}

#[tokio::test]
async fn keeps_the_connection_while_an_update_is_incomplete() {
    let install = Install::new();
    install.select(&install.release("1.0.0", SERVER));
    let client = install.client();
    assert_eq!(version_after_scan(&client).await, "1.0.0");

    fs::remove_file(install.link()).unwrap();
    assert_eq!(version_after_scan(&client).await, "1.0.0");

    install.select(&install.release("broken", "#!/bin/sh\nexit 1\n"));
    assert_eq!(version_after_scan(&client).await, "1.0.0");
    client.shutdown().await;
}
