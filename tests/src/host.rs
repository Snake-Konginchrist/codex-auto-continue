//! 模拟用户正在使用的 Codex 客户端，例如打开着会话的桌面端。
#![allow(clippy::unwrap_used)]

use std::path::Path;
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::time::timeout;

const TIMEOUT: Duration = Duration::from_secs(30);

/// 一个独立的 app-server 进程，它会一直持有自己创建的会话。
pub struct Host {
    child: Child,
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    next_id: u64,
}

impl Host {
    pub async fn start(program: &Path, codex_home: &Path) -> Self {
        let mut child = Command::new(program)
            .arg("app-server")
            .env("CODEX_HOME", codex_home)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .spawn()
            .unwrap();
        let stdin = child.stdin.take().unwrap();
        let lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut host = Self { child, stdin, lines, next_id: 0 };
        let client = json!({ "name": "test-host", "version": "0" });
        host.call("initialize", json!({ "clientInfo": client })).await;
        host.send(json!({ "method": "initialized" })).await;
        host
    }

    /// 创建会话并完成首轮执行。
    pub async fn new_session(&mut self, cwd: &Path) -> String {
        let response = self.call("thread/start", json!({ "cwd": cwd })).await;
        let id = response["thread"]["id"].as_str().unwrap().to_owned();
        assert_eq!(self.run_turn(&id, "hello").await, "completed");
        id
    }

    /// 重新打开已有会话。会话被其他进程占用时会失败。
    pub async fn open_session(&mut self, thread: &str) {
        self.call("thread/resume", json!({ "threadId": thread })).await;
    }

    /// 发送一条消息，返回该轮执行的最终状态。
    pub async fn run_turn(&mut self, thread: &str, text: &str) -> String {
        let input = json!([{ "type": "text", "text": text }]);
        self.call("turn/start", json!({ "threadId": thread, "input": input })).await;
        self.wait_turn(thread).await
    }

    /// 设置目标，返回由此触发的首轮执行的最终状态。
    pub async fn set_goal(&mut self, thread: &str, objective: &str) -> String {
        let params = json!({ "threadId": thread, "objective": objective, "status": "active" });
        self.call("thread/goal/set", params).await;
        self.wait_turn(thread).await
    }

    pub async fn wait_turn(&mut self, thread: &str) -> String {
        loop {
            let message = self.receive().await;
            if message["method"] == "turn/completed" && message["params"]["threadId"] == thread {
                return message["params"]["turn"]["status"].as_str().unwrap().to_owned();
            }
        }
    }

    /// 正常退出，释放持有的会话。
    pub async fn close(mut self) {
        drop(self.stdin);
        timeout(TIMEOUT, self.child.wait()).await.unwrap().unwrap();
    }

    async fn call(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({ "id": id, "method": method, "params": params })).await;
        loop {
            let mut message = self.receive().await;
            if message["id"] == id {
                assert!(message.get("error").is_none(), "{method}: {message}");
                return message["result"].take();
            }
        }
    }

    async fn send(&mut self, message: Value) {
        self.stdin.write_all(format!("{message}\n").as_bytes()).await.unwrap();
    }

    async fn receive(&mut self) -> Value {
        let line = timeout(TIMEOUT, self.lines.next_line()).await.unwrap().unwrap().unwrap();
        serde_json::from_str(&line).unwrap()
    }
}
