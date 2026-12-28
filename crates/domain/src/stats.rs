//! 恢复统计，由任务日志计算得出。

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::event::{EventKind, TaskEvent};
use crate::failure::FailureCategory;

/// 某个原因造成的中断次数。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InterruptionCount {
    pub category: FailureCategory,
    pub count: u32,
}

/// 一段时间内的恢复结果。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryStats {
    pub recovered: u32,
    /// 没能自动恢复的次数，包括多次失败后放弃，以及需要用户处理。
    pub unresolved: u32,
    /// 按次数从多到少排列。
    pub interruptions: Vec<InterruptionCount>,
}

impl RecoveryStats {
    /// 统计 `since` 之后的日志。
    pub fn from_events(events: &[TaskEvent], since: DateTime<Utc>) -> Self {
        let mut stats = Self::default();
        let mut counts: HashMap<FailureCategory, u32> = HashMap::new();
        for event in events.iter().filter(|event| event.created_at >= since) {
            match event.kind {
                EventKind::Recovered => stats.recovered += 1,
                EventKind::GaveUp { .. } => stats.unresolved += 1,
                EventKind::NotRecoverable { category } => {
                    stats.unresolved += 1;
                    *counts.entry(category).or_default() += 1;
                }
                EventKind::Interrupted { category } => *counts.entry(category).or_default() += 1,
                _ => {}
            }
        }
        stats.interruptions = counts
            .into_iter()
            .map(|(category, count)| InterruptionCount { category, count })
            .collect();
        // 次数相同时按名称排列，使结果稳定。
        stats
            .interruptions
            .sort_by_key(|item| (std::cmp::Reverse(item.count), item.category.to_string()));
        stats
    }
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;
    use crate::session::SessionId;

    #[test]
    fn counts_results_within_the_period() {
        let now = Utc::now();
        let event = |days, kind| TaskEvent {
            session_id: SessionId::new("a"),
            kind,
            created_at: now - TimeDelta::days(days),
        };
        let quota = FailureCategory::QuotaExhausted;
        let events = [
            event(1, EventKind::Interrupted { category: FailureCategory::Network }),
            event(1, EventKind::Interrupted { category: quota }),
            event(2, EventKind::Interrupted { category: quota }),
            event(2, EventKind::Recovered),
            event(3, EventKind::GaveUp { attempts: 8 }),
            event(40, EventKind::Recovered),
        ];
        let stats = RecoveryStats::from_events(&events, now - TimeDelta::days(30));
        assert_eq!((stats.recovered, stats.unresolved), (1, 1));
        assert_eq!(stats.interruptions[0], InterruptionCount { category: quota, count: 2 });
        assert_eq!(stats.interruptions.len(), 2);
    }
}
