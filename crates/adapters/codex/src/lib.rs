//! Codex 适配器：通过官方 app-server 协议读取状态并恢复会话。
//!
//! Codex CLI 与 ChatGPT Desktop 共用同一套本地数据和同一个协议，差别仅在于
//! 会话当时由哪个进程持有，因此两者由同一个适配器支持，不重复实现：
//!
//! - 会话空闲：由本进程启动独立的 app-server 承载执行，见 [`owned`]。
//! - 会话被桌面端或终端打开：交给持有者自己执行，见 [`handoff`]。

mod client;
mod ephemeral;
mod handoff;
mod identity;
mod mapping;
mod monitor;
mod owned;
mod protocol;
mod rpc;
mod unattended;

pub use client::CodexClient;
pub use rpc::CodexCommand;
