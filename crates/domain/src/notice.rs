//! 需要主动告知用户的结果。

use crate::event::EventKind;
use crate::settings::Settings;
use crate::task::Task;

/// 只通知最终结果。中断与重试会反复发生，逐条提醒反而会让用户忽略通知。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Recovered,
    NeedsAttention,
    GaveUp,
}

impl NoticeKind {
    pub fn of(event: &EventKind) -> Option<Self> {
        match event {
            EventKind::Recovered => Some(Self::Recovered),
            EventKind::NotRecoverable { .. } => Some(Self::NeedsAttention),
            EventKind::GaveUp { .. } => Some(Self::GaveUp),
            _ => None,
        }
    }
}

/// 一条通知。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    /// 会话标题。它通常取自用户的第一句话，因此只能显示在本机，不得发送到外部。
    pub title: String,
    /// 项目目录名，可以发送到外部。
    pub project: String,
}

impl Notice {
    pub fn new(kind: NoticeKind, task: &Task) -> Self {
        // 同时兼容两种路径分隔符。
        let project = task.cwd.rsplit(['/', '\\']).find(|part| !part.is_empty());
        Self { kind, title: task.title.clone(), project: project.unwrap_or_default().to_owned() }
    }
}

/// 发送通知的能力。
pub trait Notifier: Send + Sync {
    /// 立即返回，实际发送在后台进行，失败时只记录日志，不影响恢复流程。
    fn notify(&self, settings: &Settings, notice: Notice);
}
