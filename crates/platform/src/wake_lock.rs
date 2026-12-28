//! 阻止电脑自动睡眠。
//!
//! 只阻止因空闲而睡眠，屏幕仍会正常关闭；用户主动睡眠或合上笔记本时不起作用。

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

/// 睡眠锁。实际的锁由专用线程持有：部分系统要求在同一线程中创建与释放，
/// Linux 上的实现还会阻塞，不能在异步任务中调用。
pub struct SleepBlocker {
    commands: Sender<bool>,
}

impl SleepBlocker {
    pub fn new() -> Self {
        let (commands, receiver) = channel();
        thread::spawn(move || hold(&receiver));
        Self { commands }
    }

    /// 重复设置为相同的值没有副作用。
    pub fn set(&self, active: bool) {
        // 线程只在本对象销毁后退出，因此发送不会失败。
        let _ = self.commands.send(active);
    }
}

impl Default for SleepBlocker {
    fn default() -> Self {
        Self::new()
    }
}

fn hold(commands: &Receiver<bool>) {
    let mut lock = None;
    for active in commands {
        if !active {
            lock = None;
        } else if lock.is_none() {
            // 失败时保持为空，下一轮调度会再次尝试。常见于没有桌面环境的 Linux。
            lock = keepawake::Builder::default()
                .idle(true)
                .reason("Waiting to resume Codex sessions")
                .app_name("Codex Auto Continue")
                .app_reverse_domain("io.github.snake-konginchrist.codex-auto-continue")
                .create()
                .ok();
        }
    }
}
