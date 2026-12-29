//! 引擎测试的公共设施：可编程的假客户端与可手动推进的时钟。

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use cac_application::{Engine, Ports};
use cac_domain::{
    AgentClient, AgentError, AgentModel, Clock, Goal, GoalStatus, Notice, Notifier, ResumeChannel,
    ResumeProgress, ResumeReceipt, ResumeRequest, SessionId, SessionSnapshot, SessionSummary,
    Settings, Task, Turn, TurnOutcome, UsageSnapshot, UsageWindow, WakeLock,
};
use cac_storage::SqliteRepository;
use chrono::{DateTime, NaiveTime, TimeDelta, Utc};

pub struct FakeClock(Mutex<DateTime<Utc>>);

impl Clock for FakeClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }

    /// 固定使用 UTC，使结果与运行测试的电脑无关。
    fn local_time(&self) -> NaiveTime {
        self.now().time()
    }
}

/// 假客户端的可变状态，由测试直接改写。
pub struct World {
    pub sessions: Vec<SessionSnapshot>,
    pub allowed: Option<bool>,
    pub resets_at: DateTime<Utc>,
    pub channel: ResumeChannel,
    pub progress: ResumeProgress,
    pub resume_fails: bool,
    pub resumed: Vec<ResumeRequest>,
    pub withdrawn: usize,
    pub used_percent: i32,
    pub account: u64,
    /// 默认为很早的时间，使缓存总是过期，测试能立即看到额度变化。
    pub fetched_at: DateTime<Utc>,
    /// 临时会话收到的消息与使用的模型。
    pub ephemeral: Vec<(String, Option<String>)>,
    pub notices: Vec<Notice>,
    pub awake: bool,
}

pub struct FakeClient(pub Mutex<World>);

#[async_trait]
impl AgentClient for FakeClient {
    async fn version(&self) -> Result<String, AgentError> {
        Ok("fake/1.0".into())
    }

    async fn usage(&self) -> Result<UsageSnapshot, AgentError> {
        let world = self.0.lock().unwrap();
        let used_percent = if world.allowed == Some(false) { 100 } else { world.used_percent };
        Ok(UsageSnapshot {
            allowed: world.allowed,
            windows: vec![UsageWindow {
                used_percent,
                duration_minutes: Some(300),
                resets_at: Some(world.resets_at),
            }],
            plan: None,
            fetched_at: world.fetched_at,
        })
    }

    fn account_marker(&self) -> Option<u64> {
        Some(self.0.lock().unwrap().account)
    }

    async fn models(&self) -> Result<Vec<AgentModel>, AgentError> {
        Ok(vec![AgentModel { id: "small".into(), name: "Small".into() }])
    }

    async fn send_ephemeral(&self, message: &str, model: Option<&str>) -> Result<(), AgentError> {
        self.0.lock().unwrap().ephemeral.push((message.into(), model.map(Into::into)));
        Ok(())
    }

    async fn list_sessions(&self) -> Result<Vec<SessionSummary>, AgentError> {
        let world = self.0.lock().unwrap();
        Ok(world.sessions.iter().map(|session| session.summary.clone()).collect())
    }

    async fn inspect(&self, id: &SessionId) -> Result<SessionSnapshot, AgentError> {
        let world = self.0.lock().unwrap();
        let found = world.sessions.iter().find(|session| session.summary.id == *id);
        found.cloned().ok_or_else(|| AgentError::Unavailable("missing".into()))
    }

    async fn resume(&self, request: ResumeRequest) -> Result<ResumeReceipt, AgentError> {
        let mut world = self.0.lock().unwrap();
        if world.resume_fails {
            return Err(AgentError::Unavailable("down".into()));
        }
        let receipt = ResumeReceipt {
            channel: world.channel,
            mode: request.mode.clone(),
            baseline_turn_id: request.baseline_turn_id.clone(),
            queue_item_id: Some("q1".into()),
            requested_at: start(),
        };
        world.resumed.push(request);
        Ok(receipt)
    }

    async fn progress(
        &self,
        _: &SessionId,
        _: &ResumeReceipt,
    ) -> Result<ResumeProgress, AgentError> {
        Ok(self.0.lock().unwrap().progress)
    }

    async fn withdraw(&self, _: &SessionId, _: &ResumeReceipt) -> Result<bool, AgentError> {
        self.0.lock().unwrap().withdrawn += 1;
        Ok(true)
    }

    async fn shutdown(&self) {}
}

impl Notifier for FakeClient {
    fn notify(&self, _: &Settings, notice: Notice) {
        self.0.lock().unwrap().notices.push(notice);
    }
}

impl WakeLock for FakeClient {
    fn set(&self, active: bool) {
        self.0.lock().unwrap().awake = active;
    }
}

pub fn start() -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000, 0).unwrap()
}

pub fn session(id: &str, turn: &str, outcome: TurnOutcome) -> SessionSnapshot {
    SessionSnapshot {
        summary: SessionSummary {
            id: SessionId::new(id),
            title: id.into(),
            cwd: "/tmp".into(),
            origin: "fake".into(),
            updated_at: start(),
        },
        last_turn: Some(Turn { id: turn.into(), outcome, started_at: Some(start()) }),
        goal: None,
    }
}

pub fn with_goal(mut session: SessionSnapshot, status: GoalStatus) -> SessionSnapshot {
    session.goal = Some(Goal { objective: "目标".into(), status, updated_at: start() });
    session
}

/// 一套完整的测试环境。
pub struct Lab {
    pub engine: Engine,
    pub client: Arc<FakeClient>,
    clock: Arc<FakeClock>,
    _dir: tempfile::TempDir,
}

impl Lab {
    pub async fn new(sessions: Vec<SessionSnapshot>, settings: Settings) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let repository = SqliteRepository::open(&dir.path().join("test.db")).await.unwrap();
        let clock = Arc::new(FakeClock(Mutex::new(start())));
        let client = Arc::new(FakeClient(Mutex::new(World {
            sessions,
            allowed: Some(false),
            resets_at: start() + TimeDelta::hours(1),
            channel: ResumeChannel::Owned,
            progress: ResumeProgress::Running,
            resume_fails: false,
            resumed: Vec::new(),
            withdrawn: 0,
            used_percent: 10,
            account: 1,
            fetched_at: DateTime::UNIX_EPOCH,
            ephemeral: Vec::new(),
            notices: Vec::new(),
            awake: false,
        })));
        let ports = Ports {
            client: client.clone(),
            repository: Arc::new(repository),
            clock: clock.clone(),
            notifier: client.clone(),
            wake_lock: client.clone(),
        };
        let engine = Engine::new(ports, settings);
        Self { engine, client, clock, _dir: dir }
    }

    pub fn world<T>(&self, change: impl FnOnce(&mut World) -> T) -> T {
        change(&mut self.client.0.lock().unwrap())
    }

    /// 推进时间并执行一次调度。
    pub async fn advance(&self, seconds: i64) {
        *self.clock.0.lock().unwrap() += TimeDelta::seconds(seconds);
        self.engine.tick().await.unwrap();
    }

    pub async fn task(&self, id: &str) -> Task {
        let tasks = self.engine.tasks().await.unwrap();
        tasks.into_iter().find(|task| task.session_id.as_str() == id).unwrap()
    }
}
