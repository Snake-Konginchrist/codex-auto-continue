//! 切换账号后的处理。

use cac_domain::TaskState;

use crate::engine::Engine;
use crate::error::EngineError;

impl Engine {
    /// 登录的账号是否在上次扫描之后发生了变化。
    pub(crate) async fn account_changed(&self) -> bool {
        self.account.lock().await.is_some_and(|known| known != self.client.account_marker())
    }

    /// 记录当前账号，返回是否刚刚切换过。首次扫描没有可比较的对象，不算切换。
    ///
    /// 令牌自动刷新也会改写凭据，被当作切换时只是多查询一次额度，没有其他影响。
    pub(crate) async fn note_account(&self) -> bool {
        let marker = self.client.account_marker();
        self.account.lock().await.replace(marker).is_some_and(|known| known != marker)
    }

    /// 旧账号的额度与等待时间都不再适用，让等待额度的任务立即重新检查。
    pub(crate) async fn recheck_quota(&self) -> Result<(), EngineError> {
        self.forget_usage().await;
        let now = self.clock.now();
        for task in self.repository.list().await? {
            if task.state == TaskState::WaitingQuota {
                let next = cac_domain::Task { next_check_at: Some(now), ..task.clone() };
                self.commit(&task, &next).await?;
            }
        }
        Ok(())
    }
}
