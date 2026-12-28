//! 账户额度快照。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 一个额度窗口。窗口长度由服务端给出，不假设固定为 5 小时或 1 周。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageWindow {
    pub used_percent: i32,
    pub duration_minutes: Option<i64>,
    pub resets_at: Option<DateTime<Utc>>,
}

impl UsageWindow {
    pub fn is_exhausted(&self) -> bool {
        self.used_percent >= 100
    }
}

/// 某一时刻的额度状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UsageSnapshot {
    /// 服务端是否明确允许继续使用套餐内额度。
    ///
    /// 官方协议要求客户端不得仅凭百分比或重置时间推断额度已恢复，
    /// 因此这是判断恢复的首要依据；为空表示服务端没有给出结论。
    pub allowed: Option<bool>,
    pub windows: Vec<UsageWindow>,
    pub plan: Option<String>,
    pub fetched_at: DateTime<Utc>,
}

impl UsageSnapshot {
    /// 账户没有套餐额度的概念，例如使用 API Key 或自定义模型服务。
    pub fn unknown(now: DateTime<Utc>) -> Self {
        Self { allowed: None, windows: Vec::new(), plan: None, fetched_at: now }
    }

    /// 读取之后是否有窗口到了重置时间。此时百分比与重置时间都已过期。
    pub fn is_outdated(&self, now: DateTime<Utc>) -> bool {
        self.windows
            .iter()
            .filter_map(|window| window.resets_at)
            .any(|reset| self.fetched_at < reset && reset <= now)
    }

    /// 所有已耗尽窗口中最晚的重置时间。必须等全部窗口恢复才有意义。
    pub fn latest_exhausted_reset(&self) -> Option<DateTime<Utc>> {
        self.windows
            .iter()
            .filter(|window| window.is_exhausted())
            .filter_map(|window| window.resets_at)
            .max()
    }

    /// 是否存在尚未到重置时间的已耗尽窗口。
    pub fn has_pending_reset(&self, now: DateTime<Utc>) -> bool {
        self.windows
            .iter()
            .any(|window| window.is_exhausted() && window.resets_at.is_none_or(|reset| reset > now))
    }
}
