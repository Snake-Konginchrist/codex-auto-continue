//! 任务仓库的 SQLite 实现。

use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use cac_domain::{SessionId, StorageError, Task, TaskEvent, TaskRepository};
use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};

use crate::codec::{database, decode_event, decode_task, encode_kind, encode_task};

/// 保留的日志条数上限，防止数据库无限增长。
const MAX_EVENTS: i64 = 5_000;

/// 基于 SQLite 的任务仓库。
#[derive(Debug, Clone)]
pub struct SqliteRepository {
    pool: SqlitePool,
}

impl SqliteRepository {
    /// 打开数据库并执行迁移，文件不存在时自动创建。
    pub async fn open(path: &Path) -> Result<Self, StorageError> {
        let options = SqliteConnectOptions::new()
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .busy_timeout(Duration::from_secs(5));
        // 只有后台服务访问数据库，单连接即可保证写入顺序。
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .map_err(database)?;
        sqlx::migrate!("./migrations").run(&pool).await.map_err(database)?;
        Ok(Self { pool })
    }
}

#[async_trait]
impl TaskRepository for SqliteRepository {
    async fn list(&self) -> Result<Vec<Task>, StorageError> {
        sqlx::query("SELECT payload FROM tasks ORDER BY priority DESC, updated_at DESC")
            .fetch_all(&self.pool)
            .await
            .map_err(database)?
            .iter()
            .map(decode_task)
            .collect()
    }

    async fn find(&self, id: &SessionId) -> Result<Option<Task>, StorageError> {
        sqlx::query("SELECT payload FROM tasks WHERE session_id = ?")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(database)?
            .as_ref()
            .map(decode_task)
            .transpose()
    }

    async fn save(&self, task: &Task) -> Result<(), StorageError> {
        sqlx::query(
            "INSERT INTO tasks (session_id, state, priority, updated_at, payload)
             VALUES (?, ?, ?, ?, ?)
             ON CONFLICT (session_id) DO UPDATE SET
                 state = excluded.state,
                 priority = excluded.priority,
                 updated_at = excluded.updated_at,
                 payload = excluded.payload",
        )
        .bind(task.session_id.as_str())
        .bind(task.state.as_str())
        .bind(task.priority)
        .bind(task.updated_at.timestamp_millis())
        .bind(encode_task(task)?)
        .execute(&self.pool)
        .await
        .map_err(database)?;
        Ok(())
    }

    async fn delete(&self, id: &SessionId) -> Result<bool, StorageError> {
        let result = sqlx::query("DELETE FROM tasks WHERE session_id = ?")
            .bind(id.as_str())
            .execute(&self.pool)
            .await
            .map_err(database)?;
        Ok(result.rows_affected() > 0)
    }

    async fn append_event(&self, event: &TaskEvent) -> Result<(), StorageError> {
        let result =
            sqlx::query("INSERT INTO events (session_id, kind, created_at) VALUES (?, ?, ?)")
                .bind(event.session_id.as_str())
                .bind(encode_kind(&event.kind)?)
                .bind(event.created_at.timestamp_millis())
                .execute(&self.pool)
                .await
                .map_err(database)?;
        sqlx::query("DELETE FROM events WHERE id <= ?")
            .bind(result.last_insert_rowid() - MAX_EVENTS)
            .execute(&self.pool)
            .await
            .map_err(database)?;
        Ok(())
    }

    async fn recent_events(&self, limit: u32) -> Result<Vec<TaskEvent>, StorageError> {
        sqlx::query("SELECT * FROM events ORDER BY id DESC LIMIT ?")
            .bind(limit)
            .fetch_all(&self.pool)
            .await
            .map_err(database)?
            .iter()
            .map(decode_event)
            .collect()
    }
}
