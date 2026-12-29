//! 把 IPC 请求转换为引擎调用。这里只做转换，不包含业务判断。

use std::path::PathBuf;
use std::sync::{Arc, PoisonError, RwLock};

use async_trait::async_trait;
use cac_application::{Engine, EngineError, TaskOptions};
use cac_config::ConfigError;
use cac_domain::Settings;
use cac_ipc::{PROTOCOL_VERSION, Reply, Request, RequestHandler, StatusReply};
use cac_notify::{NotificationCenter, NotifyError};
use serde::Serialize;
use serde_json::Value;
use thiserror::Error;
use tokio::sync::watch;

#[derive(Debug, Error)]
enum HandlerError {
    #[error(transparent)]
    Engine(#[from] EngineError),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Notify(#[from] NotifyError),
    #[error("cannot encode the response: {0}")]
    Encode(#[from] serde_json::Error),
}

pub struct Handler {
    pub engine: Arc<Engine>,
    pub notifications: Arc<NotificationCenter>,
    pub config_file: PathBuf,
    pub codex_path: Arc<RwLock<Option<PathBuf>>>,
    pub stop: Arc<watch::Sender<bool>>,
}

impl Handler {
    async fn dispatch(&self, request: Request) -> Result<Value, HandlerError> {
        let engine = &self.engine;
        match request {
            Request::Status => encode(self.status().await),
            Request::Sessions => encode(engine.sessions().await?),
            Request::Tasks => encode(engine.tasks().await?),
            Request::Models => encode(engine.models().await?),
            Request::Events { limit } => encode(engine.events(limit).await?),
            Request::Watch { session_id } => encode(engine.watch(&session_id).await?),
            Request::Unwatch { session_id } => encode(engine.unwatch(&session_id).await?),
            Request::Pause { session_id } => encode(engine.pause(&session_id).await?),
            Request::Unpause { session_id } => encode(engine.unpause(&session_id).await?),
            Request::Recover { session_id } => encode(engine.recover_now(&session_id).await?),
            Request::Configure { session_id, patch } => {
                let options = TaskOptions { message: patch.message, priority: patch.priority };
                encode(engine.configure(&session_id, options).await?)
            }
            Request::Stats => encode(engine.stats().await?),
            Request::TestNotification => {
                encode(self.notifications.test(&engine.settings().await).await?)
            }
            Request::GetSettings => encode(engine.settings().await),
            Request::SaveSettings { settings } => encode(self.save_settings(*settings).await?),
            Request::Shutdown => {
                // 没有接收者说明服务已在停止过程中。
                let _ = self.stop.send(true);
                Ok(Value::Null)
            }
        }
    }

    async fn status(&self) -> StatusReply {
        let status = self.engine.status().await;
        StatusReply {
            protocol: PROTOCOL_VERSION,
            version: env!("CARGO_PKG_VERSION").to_owned(),
            enabled: self.engine.settings().await.enabled,
            codex_version: status.codex_version,
            usage: status.usage,
            last_error: status.last_error,
            last_scan_at: status.last_scan_at,
            hold: status.hold,
        }
    }

    /// 先写入文件再应用，保证重启后的行为与当前一致。
    async fn save_settings(&self, settings: Settings) -> Result<Settings, HandlerError> {
        cac_config::save(&self.config_file, &settings)?;
        self.codex_path
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .clone_from(&settings.codex_path);
        self.engine.apply_settings(settings.clone()).await?;
        Ok(settings)
    }
}

#[async_trait]
impl RequestHandler for Handler {
    async fn handle(&self, request: Request) -> Reply {
        match self.dispatch(request).await {
            Ok(value) => Reply::Ok(value),
            Err(error) => Reply::Error(error.to_string()),
        }
    }
}

fn encode(value: impl Serialize) -> Result<Value, HandlerError> {
    Ok(serde_json::to_value(value)?)
}
