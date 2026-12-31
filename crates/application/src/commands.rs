//! 用户命令：增删监视、暂停、立即恢复等。

use cac_domain::{EventKind, SessionId, Task, TaskState};
use cac_recovery::{Assessment, assess};

use crate::engine::Engine;
use crate::error::EngineError;

/// 可单独调整的任务选项。为空的字段保持不变。
#[derive(Debug, Clone, Default)]
pub struct TaskOptions {
    /// 续跑消息；空字符串表示恢复使用全局设置。
    pub message: Option<String>,
    pub priority: Option<i32>,
}

impl Engine {
    /// 开始监视一个会话。重复调用不会影响已有任务。
    pub async fn watch(&self, id: &SessionId) -> Result<Task, EngineError> {
        if let Some(task) = self.repository.find(id).await? {
            return Ok(task);
        }
        let snapshot = self.fresh_snapshot(id).await?;
        let task = Task::watch(&snapshot.summary, self.clock.now());
        self.repository.save(&task).await?;
        self.log(id, EventKind::Watched).await;
        self.wake.notify_one();
        Ok(task)
    }

    /// 停止监视并删除任务。正在进行的执行不会被打断。
    pub async fn unwatch(&self, id: &SessionId) -> Result<(), EngineError> {
        if !self.repository.delete(id).await? {
            return Err(EngineError::NotWatched(id.clone()));
        }
        self.log(id, EventKind::Unwatched).await;
        Ok(())
    }

    /// 暂停任务。
    pub async fn pause(&self, id: &SessionId) -> Result<Task, EngineError> {
        let task = self.modify(id, |task, now| Ok(task.pause(now)?)).await?;
        self.log(id, EventKind::Paused).await;
        Ok(task)
    }

    /// 取消暂停，或在用户处理完问题后重新开始监视。
    pub async fn unpause(&self, id: &SessionId) -> Result<Task, EngineError> {
        let task = self
            .modify(id, |task, now| {
                if matches!(task.state, TaskState::Paused | TaskState::NeedsAttention) {
                    task.reset_to_watching(now)?;
                }
                Ok(())
            })
            .await?;
        self.log(id, EventKind::Unpaused).await;
        self.wake.notify_one();
        Ok(task)
    }

    /// 立即尝试恢复，跳过剩余的等待时间。
    ///
    /// 这是用户的明确要求，因此也适用于不会自动恢复的中断原因；
    /// 并且不受时间段与额度保留的限制；但额度仍未恢复时依旧会继续等待，因为此时发送请求必然失败。
    pub async fn recover_now(&self, id: &SessionId) -> Result<Task, EngineError> {
        let snapshot = self.fresh_snapshot(id).await?;
        let Assessment::Failed(category) = assess(&snapshot) else {
            return Err(EngineError::NotInterrupted(id.clone()));
        };
        // 确认可以恢复之后才加入监视，否则被拒绝的会话以后会在用户不知情时自动恢复。
        self.watch(id).await?;
        let task = self
            .modify(id, |task, now| {
                if task.state.is_in_flight() {
                    return Ok(());
                }
                task.reset_to_watching(now)?;
                task.failed_turn_id = snapshot.last_turn.map(|turn| turn.id);
                task.wait(category, now, now)?;
                task.manual = true;
                Ok(())
            })
            .await?;
        self.wake.notify_one();
        Ok(task)
    }

    /// 调整任务选项。
    pub async fn configure(
        &self,
        id: &SessionId,
        options: TaskOptions,
    ) -> Result<Task, EngineError> {
        self.modify(id, |task, now| {
            if let Some(message) = options.message {
                let message = message.trim();
                task.message = (!message.is_empty()).then(|| message.to_owned());
            }
            task.priority = options.priority.unwrap_or(task.priority);
            task.updated_at = now;
            Ok(())
        })
        .await
    }
}
