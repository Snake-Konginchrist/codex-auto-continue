//! 监视阶段：扫描会话、发现中断，并为任务安排恢复时间。

use cac_domain::{EventKind, FailureCategory, SessionSnapshot, Task, TaskState};
use cac_recovery::{Assessment, assess, next_quota_check, quota_is_ready, retry_delay};
use chrono::{DateTime, TimeDelta, Utc};

use crate::engine::Engine;
use crate::error::EngineError;

impl Engine {
    /// 更新会话目录，并在开启自动监视时登记新发现的中断会话。
    pub(crate) async fn scan(&self) -> Result<(), EngineError> {
        let settings = self.settings().await;
        let switched = self.note_account().await;
        let summaries = self.client.list_sessions().await?;
        if switched {
            self.recheck_quota().await?;
        }
        let now = self.clock.now();
        for summary in &summaries {
            if self.catalog.read().await.is_fresh(summary, now) {
                continue;
            }
            // 个别会话可能已损坏或刚被删除，跳过即可。
            match self.client.inspect(&summary.id).await {
                Ok(snapshot) => self.catalog.write().await.store(snapshot),
                Err(error) => tracing::debug!(session = %summary.id, %error, "读取会话失败"),
            }
        }
        let order = summaries.into_iter().map(|summary| summary.id).collect();
        self.catalog.write().await.retain(order);
        // 额度仅用于展示，读取失败（例如使用 API Key 登录）不影响监视。
        let max_age = TimeDelta::seconds(settings.quota_poll_secs.cast_signed());
        if let Err(error) = self.usage(max_age).await {
            tracing::debug!(%error, "读取额度失败");
        }
        if settings.auto_enroll {
            let max_age = TimeDelta::hours(settings.auto_enroll_max_age_hours.into());
            self.enroll_interrupted(now - max_age).await?;
        }
        Ok(())
    }

    async fn enroll_interrupted(&self, since: DateTime<Utc>) -> Result<(), EngineError> {
        let interrupted: Vec<_> = {
            let catalog = self.catalog.read().await;
            catalog
                .iter()
                .filter(|snapshot| snapshot.summary.updated_at >= since && is_recoverable(snapshot))
                .map(|snapshot| snapshot.summary.clone())
                .collect()
        };
        for summary in interrupted {
            if self.repository.find(&summary.id).await?.is_none() {
                self.repository.save(&Task::watch(&summary, self.clock.now())).await?;
                self.log(&summary.id, EventKind::AutoWatched).await;
            }
        }
        Ok(())
    }

    /// 检查一个没有在执行的任务。
    pub(crate) async fn observe(&self, task: &Task) -> Result<(), EngineError> {
        if task.state == TaskState::Paused {
            return Ok(());
        }
        let snapshot = self.snapshot(&task.session_id).await?;
        let mut next = task.clone();
        next.title.clone_from(&snapshot.summary.title);
        next.goal_status = snapshot.goal.as_ref().map(|goal| goal.status);

        let turn_id = snapshot.last_turn.as_ref().map(|turn| turn.id.clone());
        if task.state != TaskState::Watching && task.failed_turn_id != turn_id {
            // 等待期间出现了新的一轮，说明用户已经自己继续了对话。
            next.reset_to_watching(self.clock.now())?;
            self.log(&task.session_id, EventKind::ContinuedElsewhere).await;
        }
        if next.state == TaskState::Watching
            && let Assessment::Failed(category) = assess(&snapshot)
        {
            next.failed_turn_id = turn_id;
            self.schedule(&mut next, category).await?;
        }
        if next != *task {
            self.commit(task, &next).await?;
        }
        Ok(())
    }

    /// 根据中断原因安排下一步：等待额度、等待重试，或请求用户介入。
    pub(crate) async fn schedule(
        &self,
        task: &mut Task,
        category: FailureCategory,
    ) -> Result<(), EngineError> {
        let settings = self.settings().await;
        let now = self.clock.now();
        let id = task.session_id.clone();
        if !category.is_recoverable() {
            task.need_attention(category, now)?;
            self.log(&id, EventKind::NotRecoverable { category }).await;
            return Ok(());
        }
        if task.attempts >= settings.max_attempts {
            task.need_attention(category, now)?;
            self.log(&id, EventKind::GaveUp { attempts: task.attempts }).await;
            return Ok(());
        }
        let next_check = if category.waits_for_quota() {
            // 中断刚发生时额度信息可能是旧的，因此只接受很新的缓存。
            match self.usage(TimeDelta::seconds(5)).await {
                Ok(usage) if quota_is_ready(&usage, now) => {
                    // 服务端已允许却仍因额度失败时，按退避重试，避免反复冲击。
                    now + delay(retry_delay(task.attempts, id.as_str(), &settings))
                }
                Ok(usage) => next_quota_check(Some(&usage), &settings, now),
                Err(_) => next_quota_check(None, &settings, now),
            }
        } else {
            now + delay(retry_delay(task.attempts, id.as_str(), &settings))
        };
        task.wait(category, next_check, now)?;
        self.log(&id, EventKind::Interrupted { category }).await;
        Ok(())
    }
}

fn is_recoverable(snapshot: &SessionSnapshot) -> bool {
    matches!(assess(snapshot), Assessment::Failed(category) if category.is_recoverable())
}

pub(crate) fn delay(duration: std::time::Duration) -> TimeDelta {
    TimeDelta::from_std(duration).unwrap_or(TimeDelta::MAX)
}
