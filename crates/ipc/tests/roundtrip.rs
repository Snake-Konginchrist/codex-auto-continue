//! 通过真实的本地套接字验证客户端与服务端的配合。
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use async_trait::async_trait;
use cac_domain::SessionId;
use cac_ipc::{IpcClient, IpcError, Reply, Request, RequestHandler, Server};

struct Echo;

#[async_trait]
impl RequestHandler for Echo {
    async fn handle(&self, request: Request) -> Reply {
        match request {
            Request::Watch { session_id } => Reply::Ok(session_id.as_str().into()),
            _ => Reply::Error("no".into()),
        }
    }
}

#[tokio::test]
async fn requests_reach_the_handler_and_errors_come_back() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.sock");
    let client = IpcClient::new(path.clone());
    let missing = client.call::<String>(&Request::Status).await;
    assert!(matches!(missing, Err(IpcError::NotRunning)));

    tokio::spawn(Server::bind(&path).unwrap().run(Arc::new(Echo)));
    let request = Request::Watch { session_id: SessionId::new("中文 id") };
    assert_eq!(client.call::<String>(&request).await.unwrap(), "中文 id");
    let refused = client.call::<String>(&Request::Status).await;
    assert!(matches!(refused, Err(IpcError::Refused(message)) if message == "no"));
}

#[cfg(unix)]
#[tokio::test]
async fn socket_is_private_to_the_current_user() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.sock");
    let _server = Server::bind(&path).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
}
