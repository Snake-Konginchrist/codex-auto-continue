//! 一套隔离的测试环境。
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::PathBuf;
use std::time::Duration;

use cac_adapter_codex::{CodexClient, CodexCommand};
use cac_domain::{
    AgentClient, ResumeMode, ResumeProgress, ResumeReceipt, ResumeRequest, SessionId,
    SessionSnapshot,
};
use cac_platform::find_codex;
use tempfile::TempDir;
use tokio::time::sleep;

use crate::{Host, ModelServer};

/// 设置该变量后，找不到 Codex 将视为测试失败，供 CI 使用。
const REQUIRE_CODEX: &str = "REQUIRE_CODEX";

pub struct Lab {
    pub model: ModelServer,
    pub client: CodexClient,
    pub program: PathBuf,
    pub codex_home: PathBuf,
    pub workspace: PathBuf,
    _dir: TempDir,
}

impl Lab {
    /// 准备环境。本机没有安装 Codex 时返回 `None`，由测试自行跳过。
    pub async fn new() -> Option<Self> {
        let Some(program) = find_codex(None) else {
            assert!(std::env::var_os(REQUIRE_CODEX).is_none(), "codex executable not found");
            eprintln!("skipped: codex is not installed");
            return None;
        };
        let dir = tempfile::tempdir().unwrap();
        let (codex_home, workspace) = (dir.path().join("codex"), dir.path().join("work"));
        std::fs::create_dir_all(&codex_home).unwrap();
        std::fs::create_dir_all(&workspace).unwrap();
        let model = ModelServer::start().await.unwrap();
        // 关闭内置重试，使故障立即体现为一轮失败。
        let config = format!(
            "model = \"gpt-5.2\"\nmodel_provider = \"mock\"\napproval_policy = \"never\"\n\
             [model_providers.mock]\nname = \"mock\"\nbase_url = \"{}\"\nwire_api = \"responses\"\n\
             request_max_retries = 0\nstream_max_retries = 0\n",
            model.base_url()
        );
        std::fs::write(codex_home.join("config.toml"), config).unwrap();
        let command = CodexCommand {
            program: program.clone(),
            env: vec![("CODEX_HOME".to_owned(), codex_home.display().to_string())],
        };
        let client = CodexClient::new(move || Some(command.clone()));
        Some(Self { model, client, program, codex_home, workspace, _dir: dir })
    }

    pub async fn host(&self) -> Host {
        Host::start(&self.program, &self.codex_home).await
    }

    pub async fn inspect(&self, id: &str) -> SessionSnapshot {
        self.client.inspect(&SessionId::new(id)).await.unwrap()
    }

    /// 以指定方式恢复会话。
    pub async fn resume(&self, id: &str, mode: ResumeMode) -> ResumeReceipt {
        let baseline_turn_id = self.inspect(id).await.last_turn.map(|turn| turn.id);
        let request = ResumeRequest {
            session_id: SessionId::new(id),
            mode,
            message: "CONTINUE-MARKER".to_owned(),
            idempotency_key: format!("cac-{}-0", baseline_turn_id.as_deref().unwrap_or("none")),
            baseline_turn_id,
        };
        self.client.resume(request).await.unwrap()
    }

    /// 等待进度变为期望值。交接通道最长约需 10 秒才会被对方发现。
    pub async fn wait_progress(&self, id: &str, receipt: &ResumeReceipt, want: ResumeProgress) {
        for _ in 0..150 {
            if self.client.progress(&SessionId::new(id), receipt).await.unwrap() == want {
                return;
            }
            sleep(Duration::from_millis(200)).await;
        }
        panic!("progress never became {want:?}");
    }

    /// 等待模型服务累计收到指定数量的请求。
    pub async fn wait_requests(&self, count: usize) {
        for _ in 0..150 {
            if self.model.request_count() >= count {
                return;
            }
            sleep(Duration::from_millis(200)).await;
        }
        panic!("only {} of {count} requests arrived", self.model.request_count());
    }
}
