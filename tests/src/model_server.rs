//! 模拟模型服务：可以随时切换为正常、额度耗尽或服务端错误。

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// 模型服务对请求的反应。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behavior {
    Answer,
    /// 与真实服务相同的额度耗尽响应。
    UsageLimit,
    ServerError,
}

struct State {
    behavior: Behavior,
    requests: Vec<Value>,
}

/// 本地 HTTP 服务。
#[derive(Clone)]
pub struct ModelServer {
    state: Arc<Mutex<State>>,
    port: u16,
}

impl ModelServer {
    pub async fn start() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let port = listener.local_addr()?.port();
        let state = Arc::new(Mutex::new(State { behavior: Behavior::Answer, requests: vec![] }));
        let server = Self { state, port };
        let accepting = server.clone();
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let server = accepting.clone();
                tokio::spawn(async move { server.serve(stream).await });
            }
        });
        Ok(server)
    }

    pub fn base_url(&self) -> String {
        format!("http://127.0.0.1:{}/v1", self.port)
    }

    pub fn behave(&self, behavior: Behavior) {
        self.lock().behavior = behavior;
    }

    pub fn request_count(&self) -> usize {
        self.lock().requests.len()
    }

    /// 从第 `start` 个请求起，是否有任何请求包含指定文本。
    pub fn saw_text(&self, start: usize, text: &str) -> bool {
        self.lock().requests.iter().skip(start).any(|request| request.to_string().contains(text))
    }

    async fn serve(&self, stream: TcpStream) -> std::io::Result<()> {
        let mut stream = BufReader::new(stream);
        let mut length = 0;
        let mut is_post = false;
        loop {
            let mut line = String::new();
            if stream.read_line(&mut line).await? == 0 {
                return Ok(());
            }
            is_post |= line.starts_with("POST ");
            let lower = line.to_ascii_lowercase();
            if let Some(value) = lower.strip_prefix("content-length:") {
                length = value.trim().parse().unwrap_or(0);
            }
            if line == "\r\n" {
                break;
            }
        }
        let mut body = vec![0; length];
        stream.read_exact(&mut body).await?;
        let (status, kind, payload) = if is_post {
            self.respond(&body)
        } else {
            ("404 Not Found", "text/plain", String::new())
        };
        // 稍作停顿，避免自主连续执行的目标在测试中无限快速地循环。
        tokio::time::sleep(Duration::from_millis(200)).await;
        let head = format!(
            "HTTP/1.1 {status}\r\ncontent-type: {kind}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            payload.len()
        );
        stream.write_all(head.as_bytes()).await?;
        stream.write_all(payload.as_bytes()).await?;
        stream.flush().await
    }

    fn respond(&self, body: &[u8]) -> (&'static str, &'static str, String) {
        let mut state = self.lock();
        state.requests.push(serde_json::from_slice(body).unwrap_or_default());
        match state.behavior {
            Behavior::Answer => ("200 OK", "text/event-stream", answer(state.requests.len())),
            Behavior::UsageLimit => {
                let error = json!({ "error": {
                    "type": "usage_limit_reached", "message": "limit", "plan_type": "plus",
                }});
                ("429 Too Many Requests", "application/json", error.to_string())
            }
            Behavior::ServerError => {
                ("500 Internal Server Error", "application/json", "{}".to_owned())
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// 生成一次最简单的完整回答。
fn answer(index: usize) -> String {
    let id = format!("r{index}");
    let usage = json!({
        "input_tokens": 1, "input_tokens_details": null,
        "output_tokens": 1, "output_tokens_details": null, "total_tokens": 2,
    });
    let item = json!({
        "type": "message", "role": "assistant", "id": format!("m{index}"),
        "content": [{ "type": "output_text", "text": "ok" }],
    });
    [
        json!({ "type": "response.created", "response": { "id": id } }),
        json!({ "type": "response.output_item.done", "item": item }),
        json!({ "type": "response.completed", "response": { "id": id, "usage": usage } }),
    ]
    .iter()
    .map(|event| format!("event: {}\ndata: {event}\n\n", event["type"].as_str().unwrap_or("")))
    .collect()
}
