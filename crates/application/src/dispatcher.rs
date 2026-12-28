//! 派发阶段：恢复条件满足后，在并发上限内发起恢复。

use cac_domain::{
    EventKind, FailureCategory, Hold, ResumeMode, ResumeRequest, Settings, Task, TaskState,
    UsageSnapshot,
};
use cac_recovery::{Assessment, assess, choose_mode, next_quota_check, quota_is_ready};
use chrono::TimeDelta;

use crate::engine::Engine;
use crate::error::EngineError;

impl Engine {
    /// 处理所有已到检查时间的任务。暂缓期间任务保持到期状态，只处理用户手动要求的恢复。
    pub(crate) async fn dispatch(&self, hold: Option<Hold>) -> Result<(), EngineError> {
        let settings = self.settings().await;
        if !settings.enabled {
            return Ok(());
        }
        let now = self.clock.now();
        let tasks = self.repository.list().await?;
        let in_flight = tasks.iter().filter(|task| task.state.is_in_flight()).count();
        let mut slots = settings.max_concurrent.saturating_sub(in_flight);
        // 仓库已按优先级排序，这里保持原有顺序。
        let due: Vec<_> = tasks
            .into_iter()
            .filter(|task| task.state.is_waiting())
            .filter(|task| task.next_check_at.is_none_or(|at| at <= now))
            .filter(|task| hold.is_none() || task.manual)
            .collect();
        if due.is_empty() {
            return Ok(());
        }
        // 所有任务共用同一个账户额度，查询一次即可。
        let usage = self.usage(TimeDelta::seconds(5)).await.ok();
        // 刚查询到的额度可能已低于保留比例。
        let hold = self.update_hold().await;
        for task in due {
            if !self.quota_permits(&task, usage.as_ref(), &settings).await? {
                continue;
            }
            if hold.is_some() && !task.manual {
                continue;
            }
            // 名额用完后任务保持到期状态，等下一次调度继续处理。
            if slots == 0 {
                break;
            }
            match self.launch(&task, &settings).await {
                Ok(true) => slots -= 1,
                Ok(false) => {}
                Err(error) => {
                    tracing::warn!(session = %task.session_id, %error, "发起恢复失败");
                }
            }
        }
        Ok(())
    }

    /// 额度未恢复时推迟任务。
    async fn quota_permits(
        &self,
        task: &Task,
        usage: Option<&UsageSnapshot>,
        settings: &Settings,
    ) -> Result<bool, EngineError> {
        let now = self.clock.now();
        let waiting_for_quota = task.state == TaskState::WaitingQuota;
        let blocked = match usage {
            Some(usage) if waiting_for_quota => !quota_is_ready(usage, now),
            // 等待重试的任务只在服务端明确拒绝时才改为等待额度。
            Some(usage) => usage.allowed == Some(false),
            // 查不到额度时，等待额度的任务继续等，其他任务照常重试。
            None => waiting_for_quota,
        };
        if blocked {
            let mut next = task.clone();
            let next_check = next_quota_check(usage, settings, now);
            next.wait(FailureCategory::QuotaExhausted, next_check, now)?;
            self.commit(task, &next).await?;
        }
        Ok(!blocked)
    }

    /// 发起一次恢复。返回是否占用了并发名额。
    async fn launch(&self, task: &Task, settings: &Settings) -> Result<bool, EngineError> {
        let now = self.clock.now();
        let id = &task.session_id;
        let mut next = task.clone();

        // 恢复前必须重新读取，不能使用缓存：用户可能刚刚自己继续了对话。
        let snapshot = self.fresh_snapshot(id).await?;
        let turn_id = snapshot.last_turn.as_ref().map(|turn| turn.id.clone());
        if turn_id != task.failed_turn_id || assess(&snapshot) == Assessment::InProgress {
            next.reset_to_watching(now)?;
            self.commit(task, &next).await?;
            self.log(id, EventKind::ContinuedElsewhere).await;
            return Ok(false);
        }

        let mode = choose_mode(&snapshot);
        let native_goal = matches!(mode, ResumeMode::NativeGoal { .. });
        let request = ResumeRequest {
            session_id: id.clone(),
            mode,
            message: task.message.clone().unwrap_or_else(|| settings.resume_message.clone()),
            idempotency_key: format!(
                "cac-{}-{}",
                turn_id.as_deref().unwrap_or("none"),
                task.attempts
            ),
            baseline_turn_id: turn_id,
        };
        match self.client.resume(request).await {
            Ok(receipt) => {
                let channel = receipt.channel;
                next.begin_resume(receipt.clone(), now)?;
                if self.commit(task, &next).await? {
                    self.log(id, EventKind::ResumeRequested { native_goal, channel }).await;
                    return Ok(true);
                }
                // 用户在此期间暂停或移除了任务，尽力撤回尚未执行的请求。
                self.client.withdraw(id, &receipt).await?;
                Ok(false)
            }
            Err(error) => {
                self.log(id, EventKind::ResumeFailed { error: error.to_string() }).await;
                next.attempts += 1;
                next.last_error = Some(error.to_string());
                // 发起失败与额度无关，按普通重试处理，避免长时间等待额度窗口。
                self.schedule(&mut next, FailureCategory::Network).await?;
                self.commit(task, &next).await?;
                Ok(false)
            }
        }
    }
}
