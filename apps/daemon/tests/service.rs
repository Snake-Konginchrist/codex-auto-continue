//! 后台服务的整体测试：真实的服务进程、真实的 Codex，仅模型服务为模拟。
#![allow(clippy::unwrap_used, clippy::panic)]

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use cac_domain::{GoalStatus, SessionId, Task, TaskState};
use cac_integration_tests::{Behavior, Lab};
use cac_ipc::{IpcClient, Request, StatusReply};
use serde_json::Value;
use tokio::process::{Child, Command};
use tokio::time::{sleep, timeout};

/// 缩短所有等待时间，让测试在几十秒内完成。
const FAST_SETTINGS: &str = "poll_interval_secs = 1\nbackoff_base_secs = 1\nbackoff_max_secs = 2\n";

struct Service {
    process: Child,
    client: IpcClient,
}

impl Service {
    async fn start(home: &Path, codex_home: &Path) -> Self {
        let process = Command::new(env!("CARGO_BIN_EXE_codex-auto-continue-daemon"))
            .env("CODEX_AUTO_CONTINUE_HOME", home)
            .env("CODEX_HOME", codex_home)
            .stdout(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let service = Self { process, client: IpcClient::new(home.join("daemon.sock")) };
        for _ in 0..100 {
            if service.client.call::<StatusReply>(&Request::Status).await.is_ok() {
                return service;
            }
            sleep(Duration::from_millis(100)).await;
        }
        panic!("service did not start");
    }

    async fn wait_state(&self, want: TaskState) -> Task {
        for _ in 0..200 {
            let tasks: Vec<Task> = self.client.call(&Request::Tasks).await.unwrap();
            if let Some(task) = tasks.into_iter().find(|task| task.state == want) {
                return task;
            }
            sleep(Duration::from_millis(100)).await;
        }
        panic!("task never became {want}");
    }

    async fn stop(mut self) {
        self.client.call::<Value>(&Request::Shutdown).await.unwrap();
        let status = timeout(Duration::from_secs(20), self.process.wait()).await.unwrap().unwrap();
        assert!(status.success());
    }
}

#[tokio::test]
async fn blocked_goal_is_recovered_and_survives_a_service_restart() {
    let Some(lab) = Lab::new().await else { return };
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("config.toml"), FAST_SETTINGS).unwrap();

    // 目标因服务端错误而受阻，随后用户关闭了 Codex。
    let mut host = lab.host().await;
    let id = host.new_session(&lab.workspace).await;
    lab.model.behave(Behavior::ServerError);
    assert_eq!(host.set_goal(&id, "finish the work").await, "failed");
    host.close().await;
    assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::Blocked);

    lab.model.behave(Behavior::Answer);
    let before = lab.model.request_count();
    let service = Service::start(home.path(), &lab.codex_home).await;
    let session_id = SessionId::new(&id);
    service.client.call::<Task>(&Request::Watch { session_id }).await.unwrap();
    service.wait_state(TaskState::Running).await;
    lab.wait_requests(before + 3).await;

    // 服务停止会打断执行；重新启动后应当自动接着执行。
    service.stop().await;
    let after_stop = lab.model.request_count();
    let service = Service::start(home.path(), &lab.codex_home).await;
    lab.wait_requests(after_stop + 3).await;
    service.wait_state(TaskState::Running).await;
    assert_eq!(lab.inspect(&id).await.goal.unwrap().status, GoalStatus::Active);
    service.stop().await;
}
