//! 本地进程通信：桌面端与命令行通过它操作后台服务。
//!
//! 每条消息占一行 JSON。类 Unix 系统使用 Unix Domain Socket，Windows 使用命名管道，
//! 两者都只允许当前用户访问，也都不会监听任何网络端口。

mod client;
mod endpoint;
mod framing;
mod protocol;
mod server;

pub use client::{IpcClient, IpcError};
pub use protocol::{PROTOCOL_VERSION, Reply, Request, StatusReply, TaskPatch};
pub use server::{RequestHandler, Server};
