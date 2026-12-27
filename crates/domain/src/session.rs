//! 会话快照：对外部客户端中一个对话的只读描述。

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::failure::FailureCategory;

/// 会话的唯一标识。始终使用完整 ID，绝不使用“最近一个会话”之类的模糊定位。
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct SessionId(String);

impl SessionId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SessionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// 会话列表中的一项，不含执行状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSummary {
    pub id: SessionId,
    pub title: String,
    pub cwd: String,
    /// 创建该会话的客户端名称，仅用于展示，不参与任何业务判断。
    pub origin: String,
    pub updated_at: DateTime<Utc>,
}

/// 一轮执行的结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "category")]
pub enum TurnOutcome {
    Completed,
    /// 被用户打断，或正由另一个进程执行。客户端协议无法区分这两种情况。
    Interrupted,
    Failed(FailureCategory),
    InProgress,
}

/// 会话中的一轮执行。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Turn {
    pub id: String,
    pub outcome: TurnOutcome,
    pub started_at: Option<DateTime<Utc>>,
}

/// 原生 Goal 的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GoalStatus {
    Active,
    Paused,
    Blocked,
    UsageLimited,
    BudgetLimited,
    Complete,
}

/// 会话绑定的原生 Goal。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Goal {
    pub objective: String,
    pub status: GoalStatus,
    pub updated_at: DateTime<Utc>,
}

/// 决策所需的会话完整状态。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub summary: SessionSummary,
    pub last_turn: Option<Turn>,
    pub goal: Option<Goal>,
}

/// 提供给界面展示的会话概况。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionOverview {
    pub summary: SessionSummary,
    /// 当前停在哪种错误上；为空表示没有因错误中断。
    pub failure: Option<FailureCategory>,
    pub goal_status: Option<GoalStatus>,
    pub watched: bool,
}
