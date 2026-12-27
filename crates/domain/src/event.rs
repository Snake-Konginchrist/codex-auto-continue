//! 面向用户的任务日志。
//!
//! 日志以结构化的类型保存，不保存成句的文本，以便界面按语言各自呈现。

use std::fmt;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::failure::FailureCategory;
use crate::resume::ResumeChannel;
use crate::session::SessionId;

/// 任务日志的类型。只描述状态变化，不包含对话内容，避免泄露隐私。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum EventKind {
    Watched,
    /// 由自动监视功能登记。
    AutoWatched,
    Unwatched,
    Paused,
    Unpaused,
    Interrupted {
        category: FailureCategory,
    },
    /// 该原因不能自动恢复。
    NotRecoverable {
        category: FailureCategory,
    },
    GaveUp {
        attempts: u32,
    },
    /// 会话已有新的进展，通常是用户自己继续了对话。
    ContinuedElsewhere,
    ResumeRequested {
        native_goal: bool,
        channel: ResumeChannel,
    },
    ResumeFailed {
        error: String,
    },
    Running,
    HandoffTimedOut,
    StoppedByUser,
    Recovered,
}

/// 一条任务日志。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskEvent {
    pub session_id: SessionId,
    pub kind: EventKind,
    pub created_at: DateTime<Utc>,
}

/// 供命令行与日志文件使用的英文描述；桌面端有自己的多语言文案。
impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Watched => f.write_str("watching started"),
            Self::AutoWatched => f.write_str("interrupted session found, watching automatically"),
            Self::Unwatched => f.write_str("watching stopped"),
            Self::Paused => f.write_str("paused"),
            Self::Unpaused => f.write_str("watching again"),
            Self::Interrupted { category } => write!(f, "interrupted: {category}"),
            Self::NotRecoverable { category } => {
                write!(f, "needs attention, cannot recover automatically: {category}")
            }
            Self::GaveUp { attempts } => write!(f, "gave up after {attempts} attempts"),
            Self::ContinuedElsewhere => f.write_str("session moved on by itself"),
            Self::ResumeRequested { native_goal, channel } => {
                let what = if *native_goal { "native goal reactivated" } else { "message sent" };
                let place = match channel {
                    ResumeChannel::Owned => "running in the background service",
                    ResumeChannel::HandedOff => "handed to the Codex that has it open",
                };
                write!(f, "{what}, {place}")
            }
            Self::ResumeFailed { error } => write!(f, "resume failed: {error}"),
            Self::Running => f.write_str("running again"),
            Self::HandoffTimedOut => f.write_str("no response from Codex, request withdrawn"),
            Self::StoppedByUser => f.write_str("stopped by the user, not resuming"),
            Self::Recovered => f.write_str("recovered"),
        }
    }
}
