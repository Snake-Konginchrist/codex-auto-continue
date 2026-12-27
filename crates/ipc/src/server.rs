//! IPC 服务端。

use std::io;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use interprocess::local_socket::tokio::prelude::*;
use interprocess::local_socket::tokio::{Listener, Stream};
use tokio::io::BufReader;

use crate::protocol::{Reply, Request};
use crate::{endpoint, framing};

/// 请求处理接口，由后台服务实现。
#[async_trait]
pub trait RequestHandler: Send + Sync + 'static {
    async fn handle(&self, request: Request) -> Reply;
}

/// 监听本地端点并分发请求。
pub struct Server {
    listener: Listener,
}

impl Server {
    /// 开始监听。调用前必须已取得单实例锁。
    pub fn bind(path: &Path) -> io::Result<Self> {
        Ok(Self { listener: endpoint::listen(path)? })
    }

    /// 持续接受连接。每个连接独立处理，互不阻塞。
    pub async fn run(self, handler: Arc<dyn RequestHandler>) {
        loop {
            match self.listener.accept().await {
                Ok(stream) => {
                    let handler = Arc::clone(&handler);
                    tokio::spawn(async move {
                        if let Err(error) = serve(stream, handler).await {
                            tracing::debug!(%error, "IPC 连接异常结束");
                        }
                    });
                }
                Err(error) => {
                    // 通常是文件句柄暂时耗尽，稍等片刻以免空转。
                    tracing::warn!(%error, "接受 IPC 连接失败");
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            }
        }
    }
}

async fn serve(stream: Stream, handler: Arc<dyn RequestHandler>) -> io::Result<()> {
    let mut receiver = BufReader::new(&stream);
    while let Some(request) = framing::read::<Request>(&mut receiver).await? {
        framing::write(&mut &stream, &handler.handle(request).await).await?;
    }
    Ok(())
}
