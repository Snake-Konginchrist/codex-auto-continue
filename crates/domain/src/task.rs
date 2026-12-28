//! 恢复任务：对一个会话的持续监视与恢复过程。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::DomainError;
use crate::failure::FailureCategory;
use crate::resume::ResumeReceipt;
use crate::session::{GoalStatus, SessionId, SessionSummary};
use crate::task_state::TaskState;

/// 一个被监视的会话。每个会话至多对应一个任务。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub session_id: SessionId,
    pub title: String,
    pub cwd: String,
    pub origin: String,
    pub state: TaskState,
    pub failure: Option<FailureCategory>,
    pub goal_status: Option<GoalStatus>,
    /// 本次中断以来的恢复尝试次数，成功后清零。
    pub attempts: u32,
    /// 累计成功恢复次数。
    pub recovered_count: u32,
    /// 下一次检查时间，仅等待状态有值。
    pub next_check_at: Option<DateTime<Utc>>,
    /// 触发本次恢复的那一轮执行。恢复前会再次核对，避免与用户的手动操作冲突。
    pub failed_turn_id: Option<String>,
    pub receipt: Option<ResumeReceipt>,
    /// 由用户手动要求恢复，不受时间段与额度保留的限制。旧版数据中没有该字段。
    #[serde(default)]
    pub manual: bool,
    /// 单独设置的续跑消息，为空时使用全局设置。
    pub message: Option<String>,
    /// 数值越大越优先恢复。
    pub priority: i32,
    /// 最近一次发起恢复失败的错误详情。
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    /// 开始监视一个会话。
    pub fn watch(summary: &SessionSummary, now: DateTime<Utc>) -> Self {
        Self {
            session_id: summary.id.clone(),
            title: summary.title.clone(),
            cwd: summary.cwd.clone(),
            origin: summary.origin.clone(),
            state: TaskState::Watching,
            failure: None,
            goal_status: None,
            attempts: 0,
            recovered_count: 0,
            next_check_at: None,
            failed_turn_id: None,
            receipt: None,
            manual: false,
            message: None,
            priority: 0,
            last_error: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// 等待恢复条件。根据中断原因进入等待额度或等待重试状态。
    pub fn wait(
        &mut self,
        category: FailureCategory,
        next_check_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        let state = if category.waits_for_quota() {
            TaskState::WaitingQuota
        } else {
            TaskState::WaitingRetry
        };
        self.transition(state, now)?;
        self.failure = Some(category);
        self.next_check_at = Some(next_check_at);
        self.receipt = None;
        Ok(())
    }

    /// 恢复请求已被客户端接受。
    pub fn begin_resume(
        &mut self,
        receipt: ResumeReceipt,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        self.transition(TaskState::Resuming, now)?;
        self.attempts += 1;
        self.manual = false;
        self.next_check_at = None;
        self.receipt = Some(receipt);
        Ok(())
    }

    /// 恢复后的执行已经开始。
    pub fn mark_running(&mut self, now: DateTime<Utc>) -> Result<(), DomainError> {
        self.transition(TaskState::Running, now)
    }

    /// 恢复成功，回到监视状态并清空本次中断的痕迹。
    pub fn mark_recovered(&mut self, now: DateTime<Utc>) -> Result<(), DomainError> {
        self.reset_to_watching(now)?;
        self.recovered_count += 1;
        Ok(())
    }

    /// 放弃本次恢复并重新监视，例如用户已经自己继续了对话。
    pub fn reset_to_watching(&mut self, now: DateTime<Utc>) -> Result<(), DomainError> {
        self.transition(TaskState::Watching, now)?;
        self.failure = None;
        self.attempts = 0;
        self.next_check_at = None;
        self.failed_turn_id = None;
        self.receipt = None;
        self.manual = false;
        self.last_error = None;
        Ok(())
    }

    /// 停止自动处理，等待用户介入。
    pub fn need_attention(
        &mut self,
        category: FailureCategory,
        now: DateTime<Utc>,
    ) -> Result<(), DomainError> {
        self.transition(TaskState::NeedsAttention, now)?;
        self.next_check_at = None;
        self.receipt = None;
        self.failure = Some(category);
        Ok(())
    }

    /// 用户暂停监视。
    pub fn pause(&mut self, now: DateTime<Utc>) -> Result<(), DomainError> {
        self.transition(TaskState::Paused, now)?;
        self.next_check_at = None;
        self.receipt = None;
        Ok(())
    }

    fn transition(&mut self, next: TaskState, now: DateTime<Utc>) -> Result<(), DomainError> {
        if !self.state.can_become(next) {
            return Err(DomainError::InvalidTransition { from: self.state, to: next });
        }
        self.state = next;
        self.updated_at = now;
        Ok(())
    }
}
