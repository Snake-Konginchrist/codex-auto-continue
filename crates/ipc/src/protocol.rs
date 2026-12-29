//! 请求与响应的数据结构。

use cac_domain::{Hold, SessionId, Settings, UsageSnapshot};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 协议版本。发生不兼容的变更时递增，客户端据此提示用户重启后台服务。
pub const PROTOCOL_VERSION: u32 = 1;

/// 客户端请求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "method", content = "params")]
pub enum Request {
    Status,
    Sessions,
    Tasks,
    /// 当前账号可以使用的模型。
    Models,
    Events {
        limit: u32,
    },
    Watch {
        session_id: SessionId,
    },
    Unwatch {
        session_id: SessionId,
    },
    Pause {
        session_id: SessionId,
    },
    Unpause {
        session_id: SessionId,
    },
    /// 立即尝试恢复，不再等待。
    Recover {
        session_id: SessionId,
    },
    Configure {
        session_id: SessionId,
        patch: TaskPatch,
    },
    /// 最近 30 天的恢复统计。
    Stats,
    /// 按当前设置发送一条测试通知。
    TestNotification,
    GetSettings,
    SaveSettings {
        /// 体积远大于其他请求，因此放在堆上。
        settings: Box<Settings>,
    },
    Shutdown,
}

/// 对单个任务的修改，省略的字段保持不变。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskPatch {
    pub message: Option<String>,
    pub priority: Option<i32>,
}

/// 服务端响应。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Ok(Value),
    Error(String),
}

/// 后台服务的总体状态。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StatusReply {
    pub protocol: u32,
    pub version: String,
    pub enabled: bool,
    pub codex_version: Option<String>,
    pub usage: Option<UsageSnapshot>,
    pub last_error: Option<String>,
    pub last_scan_at: Option<DateTime<Utc>>,
    /// 按用户的设置暂缓自动恢复的原因。
    pub hold: Option<Hold>,
}
