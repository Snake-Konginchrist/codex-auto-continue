//! 应用层：把领域模型、恢复策略与外部能力组合成完整的业务流程。
//!
//! 一次调度分为三个阶段，各自位于独立模块：
//!
//! 1. [`monitor`]：扫描会话，发现中断并安排恢复时间。
//! 2. [`tracker`]：跟踪已发出的恢复请求，得出成功或失败的结论。
//! 3. [`dispatcher`]：条件满足后发起恢复。

mod account;
mod catalog;
mod commands;
mod dispatcher;
mod engine;
mod error;
mod keeper;
mod monitor;
mod scheduler;
mod tracker;

pub use commands::TaskOptions;
pub use engine::{Engine, EngineStatus, Ports};
pub use error::EngineError;
pub use scheduler::run;
