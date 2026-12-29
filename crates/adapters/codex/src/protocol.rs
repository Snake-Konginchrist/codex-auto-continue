//! app-server 协议中用到的数据结构。
//!
//! 只声明实际使用的字段并忽略其余内容，以减少客户端升级带来的影响。

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::Value;

pub(crate) mod method {
    pub const INITIALIZE: &str = "initialize";
    pub const INITIALIZED: &str = "initialized";
    pub const MODEL_LIST: &str = "model/list";
    pub const RATE_LIMITS_READ: &str = "account/rateLimits/read";
    pub const THREAD_LIST: &str = "thread/list";
    pub const THREAD_READ: &str = "thread/read";
    pub const THREAD_START: &str = "thread/start";
    pub const THREAD_RESUME: &str = "thread/resume";
    pub const TURNS_LIST: &str = "thread/turns/list";
    pub const GOAL_GET: &str = "thread/goal/get";
    pub const GOAL_SET: &str = "thread/goal/set";
    pub const QUEUE_ADD: &str = "thread/queue/add";
    pub const QUEUE_LIST: &str = "thread/queue/list";
    pub const QUEUE_DELETE: &str = "thread/queue/delete";
    pub const TURN_START: &str = "turn/start";
    pub const TURN_STARTED: &str = "turn/started";
    pub const TURN_COMPLETED: &str = "turn/completed";
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct InitializeResponse {
    pub user_agent: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Page<T> {
    pub data: Vec<T>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ModelWire {
    /// 发起执行时使用的名称。
    pub model: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ThreadWire {
    pub id: String,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub preview: String,
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub originator: Option<String>,
    #[serde(default)]
    pub source: Value,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ThreadReadResponse {
    pub thread: ThreadWire,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ThreadStartResponse {
    pub thread: ThreadRef,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ThreadRef {
    pub id: String,
}

/// `turn/completed` 通知的内容。
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TurnCompleted {
    pub thread_id: String,
    pub turn: TurnWire,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum TurnStatusWire {
    Completed,
    Interrupted,
    Failed,
    InProgress,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TurnWire {
    pub id: String,
    pub status: TurnStatusWire,
    #[serde(default)]
    pub error: Option<TurnErrorWire>,
    #[serde(default)]
    pub started_at: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TurnErrorWire {
    #[serde(default)]
    pub codex_error_info: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum GoalStatusWire {
    Active,
    Paused,
    Blocked,
    UsageLimited,
    BudgetLimited,
    Complete,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GoalWire {
    pub objective: String,
    pub status: GoalStatusWire,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GoalGetResponse {
    pub goal: Option<GoalWire>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QueuedSubmissionWire {
    pub id: String,
    pub client_user_message_id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct QueueAddResponse {
    pub queued_submission: QueuedSubmissionWire,
}

#[derive(Debug, Deserialize)]
pub(crate) struct QueueDeleteResponse {
    pub deleted: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RateLimitsResponse {
    #[serde(default)]
    pub ordinary_usage_allowed: Option<bool>,
    pub rate_limits: RateLimitWire,
    #[serde(default)]
    pub rate_limits_by_limit_id: Option<HashMap<String, RateLimitWire>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RateLimitWire {
    #[serde(default)]
    pub primary: Option<WindowWire>,
    #[serde(default)]
    pub secondary: Option<WindowWire>,
    #[serde(default)]
    pub plan_type: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct WindowWire {
    pub used_percent: i32,
    #[serde(default)]
    pub window_duration_mins: Option<i64>,
    #[serde(default)]
    pub resets_at: Option<i64>,
}
