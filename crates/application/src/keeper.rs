//! 保持额度窗口处于计时状态，使重置时间不会因为没有使用而不断后移。

use cac_domain::{
    AgentError, GoalStatus, Hold, ResumeMode, ResumeProgress, ResumeReceipt, ResumeRequest,
    SessionId, SessionSnapshot,
};
use cac_recovery::{Assessment, assess, has_idle_window};
use chrono::{DateTime, TimeDelta, Utc};

use crate::engine::Engine;

/// 窗口从第一次使用时开始计时，内容并不重要，越短消耗越少。
const MESSAGE: &str = "Reply with OK and nothing else.";

/// 两次发送之间的最短间隔。服务端更新额度需要时间，过早重复只会浪费额度。
const MIN_INTERVAL_MINUTES: i64 = 15;
const MAX_INTERVAL_MINUTES: i64 = 300;

/// 发送记录。
#[derive(Debug, Default)]
pub(crate) struct Keeper {
    next_at: Option<DateTime<Utc>>,
    /// 连续发送却没有看到窗口开始计时的次数。
    fruitless: u32,
    /// 交给用户指定的会话、可能还在排队的请求。
    queued: Option<(SessionId, ResumeReceipt)>,
}

impl Keeper {
    fn is_due(&self, now: DateTime<Utc>) -> bool {
        self.next_at.is_none_or(|at| at <= now)
    }

    /// 没有效果时逐次加倍间隔：可能是服务端不提供准确的重置时间，不能一直消耗额度。
    fn sent(&mut self, now: DateTime<Utc>) {
        let factor = 2_i64.pow(self.fruitless.min(10));
        let minutes = (MIN_INTERVAL_MINUTES * factor).min(MAX_INTERVAL_MINUTES);
        self.next_at = Some(now + TimeDelta::minutes(minutes));
        self.fruitless += 1;
    }
}

impl Engine {
    /// 有窗口尚未开始时发送一条极短的消息。失败时等到下个间隔再试。
    pub(crate) async fn keep_windows_open(&self, hold: Option<Hold>) {
        let settings = self.settings().await;
        if !settings.enabled || !settings.keep_windows_open || hold == Some(Hold::QuotaReserve) {
            return;
        }
        let Some(usage) = self.status().await.usage else { return };
        let now = self.clock.now();
        {
            let mut keeper = self.keeper.lock().await;
            if !has_idle_window(&usage) {
                keeper.fruitless = 0;
                return;
            }
            if !keeper.is_due(now) {
                return;
            }
            keeper.sent(now);
        }
        match self.send_keep_message(settings.keep_windows_session.as_ref(), now).await {
            Ok(()) => tracing::info!("已使额度窗口开始计时"),
            Err(error) => tracing::warn!(%error, "未能使额度窗口开始计时"),
        }
        self.forget_usage().await;
    }

    async fn send_keep_message(
        &self,
        session: Option<&SessionId>,
        now: DateTime<Utc>,
    ) -> Result<(), AgentError> {
        self.withdraw_queued().await?;
        let Some(id) = session else {
            return self.client.send_ephemeral(MESSAGE).await;
        };
        // 会话可能已被删除，此时与其他不适合的情况一样改用临时会话。
        let turn_id = match self.client.inspect(id).await {
            Ok(snapshot) if can_take_message(&snapshot) => snapshot.last_turn.map(|turn| turn.id),
            _ => {
                tracing::info!(session = %id, "指定的会话目前不适合接收消息，改用临时会话");
                return self.client.send_ephemeral(MESSAGE).await;
            }
        };
        let request = ResumeRequest {
            session_id: id.clone(),
            mode: ResumeMode::Message,
            message: MESSAGE.to_owned(),
            idempotency_key: format!("cac-keep-{}", now.timestamp()),
            baseline_turn_id: turn_id,
        };
        let receipt = self.client.resume(request).await?;
        self.keeper.lock().await.queued = Some((id.clone(), receipt));
        Ok(())
    }

    /// 会话在别处打开但对方没有响应时，上一条消息仍在排队。先撤回，避免越积越多。
    async fn withdraw_queued(&self) -> Result<(), AgentError> {
        let Some((id, receipt)) = self.keeper.lock().await.queued.take() else { return Ok(()) };
        if self.client.progress(&id, &receipt).await? == ResumeProgress::Pending {
            self.client.withdraw(&id, &receipt).await?;
        }
        Ok(())
    }
}

/// 只向空闲的会话发送。
///
/// 出错停下的会话如果又完成了一轮，就不会再被识别为中断，原来的任务也就无法恢复；
/// 目标仍在进行时，一条消息会使它继续自主执行，消耗远超预期。
fn can_take_message(snapshot: &SessionSnapshot) -> bool {
    assess(snapshot) == Assessment::Healthy
        && snapshot.goal.as_ref().is_none_or(|goal| goal.status == GoalStatus::Complete)
}
