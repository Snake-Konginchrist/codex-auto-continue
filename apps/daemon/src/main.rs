//! 后台服务入口：组装各模块并管理生命周期。
//!
//! 本程序是唯一持有业务逻辑的进程，桌面端与命令行都只是它的客户端。

mod handler;
mod logging;
mod signals;
mod wake_lock;

use std::process::ExitCode;
use std::sync::{Arc, PoisonError, RwLock};

use cac_adapter_codex::{CodexClient, CodexCommand};
use cac_application::{Engine, Ports};
use cac_domain::SystemClock;
use cac_ipc::Server;
use cac_notify::NotificationCenter;
use cac_platform::{AppPaths, SingleInstance, find_codex};
use cac_storage::SqliteRepository;
use tokio::sync::watch;

use crate::handler::Handler;
use crate::wake_lock::SystemWakeLock;

type BoxError = Box<dyn std::error::Error>;

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // 日志系统可能尚未就绪，因此同时写到标准错误。
            tracing::error!(%error, "后台服务启动失败");
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), BoxError> {
    let paths = AppPaths::resolve()?;
    // 必须最先取得，后续的数据库迁移与套接字创建都依赖于独占访问。
    let _instance = SingleInstance::acquire(&paths.lock_file())?;
    logging::init(&paths.log_file())?;

    let settings = cac_config::load(&paths.config_file())?;
    // 适配器每次启动 Codex 时读取该路径，使设置变更无需重启即可生效。
    let codex_path = Arc::new(RwLock::new(settings.codex_path.clone()));
    let locate = {
        let codex_path = Arc::clone(&codex_path);
        move || {
            let configured = codex_path.read().unwrap_or_else(PoisonError::into_inner).clone();
            let program = find_codex(configured.as_deref())?;
            Some(CodexCommand { program, env: Vec::new() })
        }
    };

    let notifications = Arc::new(NotificationCenter::new()?);
    let ports = Ports {
        client: Arc::new(CodexClient::new(locate)),
        repository: Arc::new(SqliteRepository::open(&paths.database()).await?),
        clock: Arc::new(SystemClock),
        notifier: Arc::clone(&notifications) as _,
        wake_lock: Arc::new(SystemWakeLock::default()),
    };
    let engine = Arc::new(Engine::new(ports, settings));

    let (stop, stopped) = watch::channel(false);
    let stop = Arc::new(stop);
    let server = Server::bind(&paths.ipc_endpoint())?;
    let handler = Handler {
        engine: Arc::clone(&engine),
        notifications,
        config_file: paths.config_file(),
        codex_path,
        stop: Arc::clone(&stop),
    };
    let ipc = tokio::spawn(server.run(Arc::new(handler)));
    let scheduler = tokio::spawn(cac_application::run(Arc::clone(&engine), stopped.clone()));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "后台服务已启动");

    signals::wait_for_stop(stopped).await;
    tracing::info!("正在停止后台服务");
    // 接收端可能都已退出，此时发送失败可以忽略。
    let _ = stop.send(true);
    // 先等调度结束，避免它在释放会话之后又发起新的恢复。
    scheduler.await?;
    engine.shutdown().await;
    ipc.abort();
    Ok(())
}
