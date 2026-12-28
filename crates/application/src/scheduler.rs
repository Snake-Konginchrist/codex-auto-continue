//! 调度循环：定时或在用户操作后执行一次调度。

use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::{Instant, sleep, sleep_until};

use crate::engine::Engine;

/// 检查账号是否切换的间隔。只读取一个文件的属性，开销可以忽略。
const ACCOUNT_CHECK: Duration = Duration::from_secs(3);

/// 持续运行，直到收到停止信号。同一时刻只会有一次调度在执行。
pub async fn run(engine: Arc<Engine>, mut stop: watch::Receiver<bool>) {
    loop {
        if let Err(error) = engine.tick().await {
            tracing::warn!(%error, "本次调度未完成，稍后重试");
        }
        let interval = Duration::from_secs(engine.settings().await.poll_interval_secs);
        let next = Instant::now() + interval;
        loop {
            tokio::select! {
                () = sleep_until(next) => break,
                () = engine.wake.notified() => break,
                () = sleep(ACCOUNT_CHECK) => {}
                // 发送端被丢弃同样视为停止。
                _ = stop.wait_for(|stopped| *stopped) => return,
            }
            // 切换账号后不必等到下次扫描，界面能很快显示新账号的额度。
            if engine.account_changed().await {
                break;
            }
        }
    }
}
