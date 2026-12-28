//! 会话目录：缓存全部会话的状态，避免每次扫描都重新读取全部历史。

use std::collections::{HashMap, HashSet};

use cac_domain::{SessionId, SessionSnapshot, SessionSummary};
use chrono::{DateTime, TimeDelta, Utc};

/// 更新时间只精确到秒，且执行结果可能稍后才落盘。
/// 因此刚更新过的会话在这段时间内总是重新读取。
const SETTLE_SECONDS: i64 = 120;

#[derive(Debug, Default)]
pub(crate) struct Catalog {
    /// 按更新时间倒序排列的会话 ID。
    order: Vec<SessionId>,
    snapshots: HashMap<SessionId, SessionSnapshot>,
}

impl Catalog {
    /// 判断缓存是否仍然有效。
    pub fn is_fresh(&self, summary: &SessionSummary, now: DateTime<Utc>) -> bool {
        now - summary.updated_at > TimeDelta::seconds(SETTLE_SECONDS)
            && self
                .snapshots
                .get(&summary.id)
                .is_some_and(|known| known.summary.updated_at == summary.updated_at)
    }

    pub fn store(&mut self, snapshot: SessionSnapshot) {
        self.snapshots.insert(snapshot.summary.id.clone(), snapshot);
    }

    /// 更新已在目录中的会话。列表中没有的会话不加入，否则会被当作有效缓存。
    pub fn refresh(&mut self, snapshot: &SessionSnapshot) {
        if let Some(known) = self.snapshots.get_mut(&snapshot.summary.id) {
            known.clone_from(snapshot);
        }
    }

    /// 以最新的列表为准，移除已删除或归档的会话。
    pub fn retain(&mut self, order: Vec<SessionId>) {
        let listed: HashSet<&SessionId> = order.iter().collect();
        self.snapshots.retain(|id, _| listed.contains(id));
        self.order = order;
    }

    pub fn get(&self, id: &SessionId) -> Option<&SessionSnapshot> {
        self.snapshots.get(id)
    }

    pub fn iter(&self) -> impl Iterator<Item = &SessionSnapshot> {
        self.order.iter().filter_map(|id| self.snapshots.get(id))
    }
}
