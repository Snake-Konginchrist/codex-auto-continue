//! 引擎：持有全部依赖与共享状态，是应用层对外的唯一入口。

use std::sync::Arc;

use cac_domain::{
    AgentClient, AgentError, AgentModel, Clock, EventKind, Hold, Notice, NoticeKind, Notifier,
    RecoveryStats, SessionId, SessionOverview, SessionSnapshot, Settings, Task, TaskEvent,
    TaskRepository, UsageSnapshot, WakeLock,
};
use cac_recovery::{Assessment, assess, hold_reason};
use chrono::{DateTime, TimeDelta, Utc};
use tokio::sync::{Mutex, Notify, RwLock};

use crate::catalog::Catalog;
use crate::error::EngineError;
use crate::keeper::Keeper;

/// 恢复统计覆盖的天数。
const STATS_DAYS: i64 = 30;

/// 引擎的运行状态，供界面展示。
#[derive(Debug, Clone, Default)]
pub struct EngineStatus {
    pub codex_version: Option<String>,
    pub usage: Option<UsageSnapshot>,
    /// 最近一次与 Codex 通信失败的原因，恢复正常后清空。
    pub last_error: Option<String>,
    pub last_scan_at: Option<DateTime<Utc>>,
    /// 按用户的设置暂缓自动恢复的原因。
    pub hold: Option<Hold>,
}

/// 引擎所依赖的外部能力。
pub struct Ports {
    pub client: Arc<dyn AgentClient>,
    pub repository: Arc<dyn TaskRepository>,
    pub clock: Arc<dyn Clock>,
    pub notifier: Arc<dyn Notifier>,
    pub wake_lock: Arc<dyn WakeLock>,
}

/// 恢复引擎。
///
/// 并发约定：调度循环是唯一会发起恢复的执行者，用户命令可以同时修改任务。
/// 与外部通信期间不持有任何锁，写回时通过 [`Engine::commit`] 检测冲突，
/// 以用户的修改为准，因此界面操作永远不会被缓慢的网络请求阻塞。
pub struct Engine {
    pub(crate) client: Arc<dyn AgentClient>,
    pub(crate) repository: Arc<dyn TaskRepository>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) catalog: RwLock<Catalog>,
    pub(crate) wake: Notify,
    pub(crate) keeper: Mutex<Keeper>,
    /// 上次扫描时的账号标记；外层为空表示还没有扫描过。
    pub(crate) account: Mutex<Option<Option<u64>>>,
    notifier: Arc<dyn Notifier>,
    wake_lock: Arc<dyn WakeLock>,
    settings: RwLock<Settings>,
    status: RwLock<EngineStatus>,
    /// 保证“读取、比较、写入”三步不被其他写入打断。
    write_gate: Mutex<()>,
}

impl Engine {
    pub fn new(ports: Ports, settings: Settings) -> Self {
        Self {
            client: ports.client,
            repository: ports.repository,
            clock: ports.clock,
            notifier: ports.notifier,
            wake_lock: ports.wake_lock,
            catalog: RwLock::default(),
            wake: Notify::new(),
            keeper: Mutex::default(),
            account: Mutex::default(),
            settings: RwLock::new(settings),
            status: RwLock::default(),
            write_gate: Mutex::default(),
        }
    }

    pub async fn settings(&self) -> Settings {
        self.settings.read().await.clone()
    }

    /// 应用新的设置并立即触发一次调度。
    pub async fn apply_settings(&self, settings: Settings) -> Result<(), EngineError> {
        settings.validate()?;
        *self.settings.write().await = settings;
        self.wake.notify_one();
        Ok(())
    }

    pub async fn status(&self) -> EngineStatus {
        self.status.read().await.clone()
    }

    pub async fn tasks(&self) -> Result<Vec<Task>, EngineError> {
        Ok(self.repository.list().await?)
    }

    pub async fn events(&self, limit: u32) -> Result<Vec<TaskEvent>, EngineError> {
        Ok(self.repository.recent_events(limit).await?)
    }

    /// 当前账号可以使用的模型。
    pub async fn models(&self) -> Result<Vec<AgentModel>, EngineError> {
        Ok(self.client.models().await?)
    }

    /// 最近一段时间的恢复统计。
    pub async fn stats(&self) -> Result<RecoveryStats, EngineError> {
        let events = self.repository.recent_events(u32::MAX).await?;
        Ok(RecoveryStats::from_events(&events, self.clock.now() - TimeDelta::days(STATS_DAYS)))
    }

    /// 全部会话及其中断情况。
    pub async fn sessions(&self) -> Result<Vec<SessionOverview>, EngineError> {
        let watched: Vec<SessionId> =
            self.repository.list().await?.into_iter().map(|task| task.session_id).collect();
        let catalog = self.catalog.read().await;
        Ok(catalog
            .iter()
            .map(|snapshot| SessionOverview {
                summary: snapshot.summary.clone(),
                failure: match assess(snapshot) {
                    Assessment::Failed(category) => Some(category),
                    _ => None,
                },
                goal_status: snapshot.goal.as_ref().map(|goal| goal.status),
                watched: watched.contains(&snapshot.summary.id),
            })
            .collect())
    }

    /// 停止所有由本进程承载的执行。
    pub async fn shutdown(&self) {
        self.wake_lock.set(false);
        self.client.shutdown().await;
    }

    /// 执行一次完整的调度。单个任务出错不影响其他任务。
    pub async fn tick(&self) -> Result<(), EngineError> {
        let scan = self.scan().await;
        self.record_health(&scan).await;
        scan?;
        for task in self.repository.list().await? {
            let result = if task.state.is_in_flight() {
                self.track(&task).await
            } else {
                self.observe(&task).await
            };
            if let Err(error) = result {
                tracing::warn!(session = %task.session_id, %error, "检查任务失败");
            }
        }
        let hold = self.update_hold().await;
        self.keep_windows_open(hold).await;
        self.dispatch(hold).await?;
        self.update_wake_lock().await
    }

    /// 仅在有事可等时阻止睡眠：正在执行，或等待额度与重试。
    async fn update_wake_lock(&self) -> Result<(), EngineError> {
        let settings = self.settings().await;
        let busy = |task: &Task| task.state.is_in_flight() || task.state.is_waiting();
        let active = settings.enabled
            && settings.keep_awake
            && self.repository.list().await?.iter().any(busy);
        self.wake_lock.set(active);
        Ok(())
    }

    /// 写回任务。若任务在处理期间被用户修改或删除，则放弃写入并返回 `false`。
    pub(crate) async fn commit(
        &self,
        original: &Task,
        updated: &Task,
    ) -> Result<bool, EngineError> {
        let _guard = self.write_gate.lock().await;
        if self.repository.find(&original.session_id).await?.as_ref() != Some(original) {
            tracing::info!(session = %original.session_id, "任务已被修改，放弃本次更新");
            return Ok(false);
        }
        self.repository.save(updated).await?;
        Ok(true)
    }

    /// 由用户命令直接修改任务。
    pub(crate) async fn modify<F>(&self, id: &SessionId, change: F) -> Result<Task, EngineError>
    where
        F: FnOnce(&mut Task, DateTime<Utc>) -> Result<(), EngineError> + Send,
    {
        let _guard = self.write_gate.lock().await;
        let mut task =
            self.repository.find(id).await?.ok_or_else(|| EngineError::NotWatched(id.clone()))?;
        change(&mut task, self.clock.now())?;
        self.repository.save(&task).await?;
        Ok(task)
    }

    /// 优先使用本次扫描的结果，不在扫描范围内时单独读取。
    pub(crate) async fn snapshot(&self, id: &SessionId) -> Result<SessionSnapshot, EngineError> {
        if let Some(snapshot) = self.catalog.read().await.get(id) {
            return Ok(snapshot.clone());
        }
        self.fresh_snapshot(id).await
    }

    /// 绕过缓存读取最新状态，并同步更新会话目录，使后续判断基于同一份数据。
    pub(crate) async fn fresh_snapshot(
        &self,
        id: &SessionId,
    ) -> Result<SessionSnapshot, EngineError> {
        let snapshot = self.client.inspect(id).await?;
        self.catalog.write().await.refresh(&snapshot);
        Ok(snapshot)
    }

    /// 查询额度。`max_age` 之内的缓存可以直接使用。
    pub(crate) async fn usage(&self, max_age: TimeDelta) -> Result<UsageSnapshot, AgentError> {
        let now = self.clock.now();
        if let Some(usage) = &self.status.read().await.usage
            && now - usage.fetched_at < max_age
            && !usage.is_outdated(now)
        {
            return Ok(usage.clone());
        }
        let usage = match self.client.usage().await {
            // 服务端明确不提供额度信息时，按“未知”处理：由有次数上限的重试来探测，
            // 否则这类账户的任务会永远等待。连接失败则属于暂时问题，继续向上报告。
            Err(AgentError::Rejected { .. }) => UsageSnapshot::unknown(now),
            result => result?,
        };
        self.status.write().await.usage = Some(usage.clone());
        Ok(usage)
    }

    pub(crate) async fn forget_usage(&self) {
        self.status.write().await.usage = None;
    }

    /// 重新判断是否需要暂缓恢复，并公布给界面。
    pub(crate) async fn update_hold(&self) -> Option<Hold> {
        let settings = self.settings().await;
        let mut status = self.status.write().await;
        status.hold = hold_reason(&settings, self.clock.local_time(), status.usage.as_ref());
        status.hold
    }

    /// 记录一条用户可见的日志，并在得出最终结果时通知用户。日志写入失败不应影响恢复流程。
    pub(crate) async fn log(&self, id: &SessionId, kind: EventKind) {
        tracing::info!(session = %id, "{kind}");
        if let Some(notice) = NoticeKind::of(&kind)
            && let Ok(Some(task)) = self.repository.find(id).await
        {
            self.notifier.notify(&self.settings().await, Notice::new(notice, &task));
        }
        let event = TaskEvent { session_id: id.clone(), kind, created_at: self.clock.now() };
        if let Err(error) = self.repository.append_event(&event).await {
            tracing::warn!(%error, "写入日志失败");
        }
    }

    async fn record_health(&self, scan: &Result<(), EngineError>) {
        let version = match scan {
            Ok(()) => self.client.version().await.ok(),
            Err(_) => None,
        };
        let mut status = self.status.write().await;
        status.last_scan_at = Some(self.clock.now());
        status.last_error = scan.as_ref().err().map(ToString::to_string);
        status.codex_version = version.or(status.codex_version.take());
    }
}
