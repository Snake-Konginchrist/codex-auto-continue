//! 停止信号：系统信号或客户端的关闭请求，任一到达即停止。

use tokio::sync::watch;

pub async fn wait_for_stop(mut stopped: watch::Receiver<bool>) {
    tokio::select! {
        _ = stopped.wait_for(|stopped| *stopped) => {}
        () = system_signal() => {}
    }
}

#[cfg(unix)]
async fn system_signal() {
    use tokio::signal::unix::{SignalKind, signal};
    // 注册失败时只依赖 Ctrl+C，不影响服务运行。
    let Ok(mut terminate) = signal(SignalKind::terminate()) else {
        return interrupt().await;
    };
    tokio::select! {
        _ = terminate.recv() => {}
        () = interrupt() => {}
    }
}

#[cfg(windows)]
async fn system_signal() {
    interrupt().await;
}

async fn interrupt() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::warn!(%error, "无法监听中断信号");
        // 监听失败不等于收到信号，保持等待，由其他方式停止服务。
        std::future::pending::<()>().await;
    }
}
