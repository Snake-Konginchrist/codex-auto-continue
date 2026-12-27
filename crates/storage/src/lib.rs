//! 数据持久化：以 SQLite 实现领域层定义的任务仓库。

mod codec;
mod repository;

pub use repository::SqliteRepository;
