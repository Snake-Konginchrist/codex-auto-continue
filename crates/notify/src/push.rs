//! 通过 HTTP 发送推送。
//!
//! 地址中通常含有密钥，因此错误信息与日志都不得包含地址。

use std::time::Duration;

use crate::NotifyError;
use crate::format::{Body, push, rejection};

const TIMEOUT: Duration = Duration::from_secs(15);
/// 展示给用户的错误说明的最大字符数。
const REASON_CHARS: usize = 200;

#[derive(Clone)]
pub(crate) struct Client(reqwest::Client);

impl Client {
    pub fn new() -> Result<Self, NotifyError> {
        let client = reqwest::Client::builder()
            .timeout(TIMEOUT)
            // 重定向可能把消息带到用户没有填写的地址。
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(failed)?;
        Ok(Self(client))
    }

    pub async fn send(&self, url: &str, title: &str, detail: &str) -> Result<(), NotifyError> {
        let push = push(url, title, detail);
        let request = self.0.post(&push.url);
        let request = match push.body {
            Body::Json(value) => request.json(&value),
            Body::Form(fields) => request.form(&fields),
            Body::Text(text) => request.body(text),
        };
        let response = request.send().await.map_err(failed)?;
        let status = response.status();
        let text = response.text().await.map_err(failed)?;
        let reason = if status.is_success() {
            rejection(&text)
        } else {
            Some(rejection(&text).map_or_else(
                || format!("HTTP {status}"),
                |reason| format!("HTTP {status}: {reason}"),
            ))
        };
        match reason {
            Some(reason) => Err(NotifyError::Push(reason.chars().take(REASON_CHARS).collect())),
            None => Ok(()),
        }
    }
}

/// 去掉错误中的地址，并补充最底层的原因，否则只会看到“发送请求失败”。
fn failed(error: reqwest::Error) -> NotifyError {
    let error = error.without_url();
    let mut cause: &dyn std::error::Error = &error;
    while let Some(source) = cause.source() {
        cause = source;
    }
    NotifyError::Push(cause.to_string())
}

#[cfg(test)]
mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// 只接收一个请求，返回指定的状态与内容。
    async fn serve(response: &'static str) -> (String, tokio::task::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/secret-key", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut request = String::new();
            while !request.ends_with('}') {
                let mut buffer = [0; 4096];
                let count = stream.read(&mut buffer).await.unwrap();
                request.push_str(std::str::from_utf8(&buffer[..count]).unwrap());
            }
            stream.write_all(response.as_bytes()).await.unwrap();
            request
        });
        (url, server)
    }

    #[tokio::test]
    async fn sends_the_message_and_reports_refusals_without_the_address() {
        let client = Client::new().unwrap();
        let (url, server) = serve("HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n").await;
        client.send(&url, "T", "shop").await.unwrap();
        assert!(server.await.unwrap().ends_with(r#"{"body":"shop","title":"T"}"#));

        let (url, _server) = serve("HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n").await;
        let error = client.send(&url, "T", "shop").await.unwrap_err().to_string();
        assert!(error.contains("403") && !error.contains("secret"), "{error}");

        let error = client.send("http://127.0.0.1:1/secret", "T", "").await.unwrap_err();
        assert!(!error.to_string().contains("secret"), "{error}");
    }
}
