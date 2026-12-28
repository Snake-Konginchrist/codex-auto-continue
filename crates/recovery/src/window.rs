//! 判断额度窗口是否还没有开始计时。

use cac_domain::{UsageSnapshot, UsageWindow};
use chrono::TimeDelta;

/// 重置时间与“此刻加上窗口长度”之间允许的误差，用于抵消网络延迟与取整。
const TOLERANCE_SECONDS: i64 = 60;

/// 是否有窗口在等待第一次使用。
///
/// 尚未开始的窗口没有用量，重置时间也总是“此刻加上窗口长度”，会不断后移。
/// 有窗口已用尽时发送消息必然失败，因此不算。
pub fn has_idle_window(usage: &UsageSnapshot) -> bool {
    usage.allowed != Some(false)
        && !usage.windows.iter().any(UsageWindow::is_exhausted)
        && usage.windows.iter().any(|window| is_idle(window, usage))
}

fn is_idle(window: &UsageWindow, usage: &UsageSnapshot) -> bool {
    if window.used_percent > 0 {
        return false;
    }
    match (window.resets_at, window.duration_minutes) {
        (None, _) => true,
        (Some(reset), Some(minutes)) => {
            let full = TimeDelta::minutes(minutes) - TimeDelta::seconds(TOLERANCE_SECONDS);
            reset - usage.fetched_at >= full
        }
        // 不知道窗口长度就无法判断，宁可不发送。
        (Some(_), None) => false,
    }
}
