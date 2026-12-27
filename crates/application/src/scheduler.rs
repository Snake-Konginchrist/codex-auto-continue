//! 调度循环：定时或在用户操作后执行一次调度。

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::sleep;

use crate::engine::Engine;

/// 持续运行，直到收到停止信号。同一时刻只会有一次调度在执行。
pub async fn run(engine: Arc<Engine>, mut stop: watch::Receiver<bool>) {
    loop {
        if let Err(error) = engine.tick().await {
            tracing::warn!(%error, "本次调度未完成，稍后重试");
        }
        let interval = Duration::from_secs(engine.settings().await.poll_interval_secs);
        tokio::select! {
            () = sleep(interval) => {}
            () = engine.wake.notified() => {}
            // 发送端被丢弃同样视为停止。
            _ = stop.wait_for(|stopped| *stopped) => return,
        }
    }
}
