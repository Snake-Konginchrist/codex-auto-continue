//! 恢复策略：纯函数，不做任何输入输出。
//!
//! 所有“要不要恢复、怎么恢复、何时恢复”的判断集中在这里，便于单独测试与审查。

pub mod assessment;
pub mod hold;
pub mod plan;
pub mod timing;
pub mod window;

pub use assessment::{Assessment, assess};
pub use hold::hold_reason;
pub use plan::choose_mode;
pub use timing::{next_quota_check, quota_is_ready, retry_delay};
pub use window::has_idle_window;
