//! 恢复条件已满足，但按用户的设置暂不恢复的原因。

use std::fmt;

use serde::{Deserialize, Serialize};

/// 对所有任务同时生效；用户手动要求的恢复不受限制。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hold {
    /// 不在允许恢复的时间段内。
    OutsideHours,
    /// 剩余额度已低于用户要求保留的比例。
    QuotaReserve,
}

impl fmt::Display for Hold {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OutsideHours => "outside the hours allowed for resuming",
            Self::QuotaReserve => "remaining usage is reserved",
        })
    }
}
