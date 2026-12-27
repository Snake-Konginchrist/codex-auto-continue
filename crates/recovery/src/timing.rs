//! 恢复时机：额度检查时间与重试退避。

use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::Duration;

use cac_domain::{Settings, UsageSnapshot};
use chrono::{DateTime, TimeDelta, Utc};

/// 额度是否已经恢复。
///
/// 以服务端的明确结论为准。旧版客户端不提供该结论时，
/// 才退回到“没有未到期的耗尽窗口”这一较弱的判断；若判断有误，
/// 恢复会再次以额度错误结束并重新等待，不会造成额外消耗。
pub fn quota_is_ready(usage: &UsageSnapshot, now: DateTime<Utc>) -> bool {
    usage.allowed.unwrap_or_else(|| !usage.has_pending_reset(now))
}

/// 下一次查询额度的时间。
///
/// 已知重置时间时直接等到那时，避免无意义的轮询；同时仍以较长间隔复查，
/// 因为用户可能提前重置额度或购买了额外用量。
pub fn next_quota_check(
    usage: Option<&UsageSnapshot>,
    settings: &Settings,
    now: DateTime<Utc>,
) -> DateTime<Utc> {
    let poll = now + seconds(settings.quota_poll_secs);
    let reset = usage
        .and_then(UsageSnapshot::latest_exhausted_reset)
        .map(|reset| reset + seconds(settings.reset_grace_secs))
        .filter(|reset| *reset > now);
    reset.map_or(poll, |reset| reset.min(poll))
}

/// 第 `attempt` 次重试前的等待时间，从 0 开始计数。
///
/// 指数增长并设上限，再叠加最多 20% 的抖动，避免多个任务同时重试。
/// 抖动由会话 ID 推导而不是随机生成，使结果可预测、可测试。
pub fn retry_delay(attempt: u32, session_key: &str, settings: &Settings) -> Duration {
    let factor = 2_u64.saturating_pow(attempt.min(32));
    let base = settings.backoff_base_secs.saturating_mul(factor).min(settings.backoff_max_secs);
    let mut hasher = DefaultHasher::new();
    (session_key, attempt).hash(&mut hasher);
    let jitter = base * (hasher.finish() % 21) / 100;
    Duration::from_secs(base + jitter)
}

fn seconds(value: u64) -> TimeDelta {
    TimeDelta::seconds(i64::try_from(value).unwrap_or(i64::MAX / 1000))
}
