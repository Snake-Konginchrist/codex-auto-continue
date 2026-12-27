//! 跟踪阶段：确认恢复是否真正生效，并得出成功或失败的结论。
//!
//! “请求已发送”不等于“任务已恢复”。只有观察到新的一轮执行，且它正常结束，
//! 才算恢复成功。

use cac_domain::{
    EventKind, FailureCategory, GoalStatus, ResumeProgress, ResumeReceipt, SessionSnapshot, Task,
    TaskState,
};
use cac_recovery::{Assessment, assess};
use chrono::TimeDelta;

use crate::engine::Engine;
use crate::error::EngineError;

/// 恢复后至少执行这么久才再次中断，就认为取得了实际进展。
///
/// 长任务会跨越多个额度周期，每个周期都会中断一次，不应因此耗尽尝试次数。
const PROGRESS_MINUTES: i64 = 5;

impl Engine {
    /// 检查一个正在恢复的任务。
    pub(crate) async fn track(&self, task: &Task) -> Result<(), EngineError> {
        let progress = match &task.receipt {
            Some(receipt) => self.client.progress(&task.session_id, receipt).await?,
            None => ResumeProgress::Lost,
        };
        match progress {
            ResumeProgress::Pending => self.check_timeout(task).await,
            ResumeProgress::Running if task.state == TaskState::Running => Ok(()),
            ResumeProgress::Running => {
                let mut next = task.clone();
                next.mark_running(self.clock.now())?;
                self.commit(task, &next).await?;
                self.log(&task.session_id, EventKind::Running).await;
                Ok(())
            }
            ResumeProgress::Settled => self.conclude(task, false).await,
            ResumeProgress::Lost => self.conclude(task, true).await,
        }
    }

    /// 对方迟迟没有开始执行时撤回请求，稍后重试。
    async fn check_timeout(&self, task: &Task) -> Result<(), EngineError> {
        let Some(receipt) = &task.receipt else {
            return Ok(());
        };
        let limit = self.settings().await.handoff_timeout_secs.cast_signed();
        if self.clock.now() - receipt.requested_at < TimeDelta::seconds(limit) {
            return Ok(());
        }
        // 无法撤回说明对方刚好开始执行，下一次检查会得到新的进度。
        if !self.client.withdraw(&task.session_id, receipt).await? {
            return Ok(());
        }
        let mut next = task.clone();
        self.log(&task.session_id, EventKind::HandoffTimedOut).await;
        self.schedule(&mut next, task.failure.unwrap_or(FailureCategory::Network)).await?;
        self.commit(task, &next).await?;
        Ok(())
    }

    /// 执行已停止，读取最终状态并得出结论。
    async fn conclude(&self, task: &Task, host_lost: bool) -> Result<(), EngineError> {
        let id = &task.session_id;
        let snapshot = self.fresh_snapshot(id).await?;
        let turn_id = snapshot.last_turn.as_ref().map(|turn| turn.id.clone());
        let advanced = turn_id != task.failed_turn_id;
        let mut next = task.clone();
        next.goal_status = snapshot.goal.as_ref().map(|goal| goal.status);
        next.failed_turn_id = turn_id;

        match assess(&snapshot) {
            // 状态已更新为执行中，等它结束再下结论。
            Assessment::InProgress => return Ok(()),
            Assessment::Failed(category) => {
                if advanced && self.made_progress(task.receipt.as_ref()) {
                    next.attempts = 0;
                }
                self.schedule(&mut next, category).await?;
            }
            // 承载执行的进程意外退出，任务并没有完成，需要接着执行。
            Assessment::Interrupted | Assessment::Healthy
                if host_lost && was_cut_short(&snapshot) =>
            {
                self.schedule(&mut next, FailureCategory::HostTerminated).await?;
            }
            Assessment::Interrupted => {
                next.reset_to_watching(self.clock.now())?;
                self.log(id, EventKind::StoppedByUser).await;
            }
            Assessment::Healthy => {
                next.mark_recovered(self.clock.now())?;
                self.log(id, EventKind::Recovered).await;
            }
        }
        self.commit(task, &next).await?;
        Ok(())
    }

    fn made_progress(&self, receipt: Option<&ResumeReceipt>) -> bool {
        receipt.is_some_and(|receipt| {
            self.clock.now() - receipt.requested_at >= TimeDelta::minutes(PROGRESS_MINUTES)
        })
    }
}

/// 进程退出时任务是否尚未完成：最后一轮被打断，或目标仍处于激活状态。
fn was_cut_short(snapshot: &SessionSnapshot) -> bool {
    assess(snapshot) == Assessment::Interrupted
        || snapshot.goal.as_ref().is_some_and(|goal| goal.status == GoalStatus::Active)
}
