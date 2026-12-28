//! 恢复条件已满足时，是否应按用户的设置暂缓。

use cac_domain::{Hold, Settings, UsageSnapshot};
use chrono::NaiveTime;

/// `local_time` 必须是用户所在时区的时间。查不到额度时不限制，由恢复的结果说明问题。
pub fn hold_reason(
    settings: &Settings,
    local_time: NaiveTime,
    usage: Option<&UsageSnapshot>,
) -> Option<Hold> {
    if settings.active_hours.is_some_and(|hours| !hours.contains(local_time)) {
        return Some(Hold::OutsideHours);
    }
    let reserve = i32::from(settings.reserve_percent);
    let below = |usage: &UsageSnapshot| {
        usage.windows.iter().any(|window| 100 - window.used_percent < reserve)
    };
    // 任何一个窗口用尽都会使 Codex 停下，因此只要有一个低于保留比例就暂缓。
    (reserve > 0 && usage.is_some_and(below)).then_some(Hold::QuotaReserve)
}
