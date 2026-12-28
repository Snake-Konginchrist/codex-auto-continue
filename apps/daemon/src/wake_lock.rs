//! 把系统的睡眠锁接入引擎。

use cac_domain::WakeLock;
use cac_platform::SleepBlocker;

#[derive(Default)]
pub struct SystemWakeLock(SleepBlocker);

impl WakeLock for SystemWakeLock {
    fn set(&self, active: bool) {
        self.0.set(active);
    }
}
