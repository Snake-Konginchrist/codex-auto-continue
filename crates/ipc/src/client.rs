//! IPC 客户端。

use std::io;
use std::path::PathBuf;
use std::time::Duration;

use interprocess::local_socket::tokio::Stream;
use interprocess::local_socket::tokio::prelude::*;
use serde::de::DeserializeOwned;
use thiserror::Error;
use tokio::io::BufReader;
use tokio::time::timeout;

use crate::protocol::{Reply, Request};
use crate::{endpoint, framing};

const TIMEOUT: Duration = Duration::from_secs(100);

#[derive(Debug, Error)]
pub enum IpcError {
    /// 后台服务没有运行。
    #[error("the background service is not running")]
    NotRunning,
    #[error("the background service did not respond in time")]
    Timeout,
    #[error("communication with the background service failed: {0}")]
    Io(#[from] io::Error),
    /// 后台服务拒绝了请求，内容可以直接展示给用户。
    #[error("{0}")]
    Refused(String),
    #[error("the background service returned unexpected data: {0}")]
    Protocol(#[from] serde_json::Error),
}

/// 每次请求使用独立的连接，后台服务重启后无需额外处理重连。
#[derive(Debug, Clone)]
pub struct IpcClient {
    endpoint: PathBuf,
}

impl IpcClient {
    pub fn new(endpoint: PathBuf) -> Self {
        Self { endpoint }
    }

    pub async fn call<T: DeserializeOwned>(&self, request: &Request) -> Result<T, IpcError> {
        match timeout(TIMEOUT, self.exchange(request)).await.map_err(|_| IpcError::Timeout)?? {
            Reply::Ok(value) => Ok(serde_json::from_value(value)?),
            Reply::Error(message) => Err(IpcError::Refused(message)),
        }
    }

    async fn exchange(&self, request: &Request) -> Result<Reply, IpcError> {
        // 任何连接失败都意味着服务不可用：端点不存在，或残留的套接字无人监听。
        let stream = Stream::connect(endpoint::name(&self.endpoint)?)
            .await
            .map_err(|_| IpcError::NotRunning)?;
        framing::write(&mut &stream, request).await?;
        framing::read(&mut BufReader::new(&stream)).await?.ok_or(IpcError::NotRunning)
    }
}
