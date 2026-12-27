//! 集成测试设施：真实的 Codex 程序，配合本地模拟的模型服务。
//!
//! 每个测试使用独立的 `CODEX_HOME`，不会读取或修改用户的会话，也不消耗任何额度。

mod host;
mod lab;
mod model_server;

pub use host::Host;
pub use lab::Lab;
pub use model_server::{Behavior, ModelServer};
