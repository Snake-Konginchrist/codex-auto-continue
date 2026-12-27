//! 领域对象与数据库字段之间的转换。

use cac_domain::{EventKind, SessionId, StorageError, Task, TaskEvent};
use chrono::DateTime;
use sqlx::Row;
use sqlx::sqlite::SqliteRow;

pub(crate) fn encode_task(task: &Task) -> Result<String, StorageError> {
    serde_json::to_string(task).map_err(corrupted)
}

pub(crate) fn decode_task(row: &SqliteRow) -> Result<Task, StorageError> {
    let payload: String = row.try_get("payload").map_err(database)?;
    serde_json::from_str(&payload).map_err(corrupted)
}

pub(crate) fn encode_kind(kind: &EventKind) -> Result<String, StorageError> {
    serde_json::to_string(kind).map_err(corrupted)
}

pub(crate) fn decode_event(row: &SqliteRow) -> Result<TaskEvent, StorageError> {
    let kind: String = row.try_get("kind").map_err(database)?;
    let millis: i64 = row.try_get("created_at").map_err(database)?;
    let session: String = row.try_get("session_id").map_err(database)?;
    Ok(TaskEvent {
        session_id: SessionId::new(session),
        kind: serde_json::from_str(&kind).map_err(corrupted)?,
        created_at: DateTime::from_timestamp_millis(millis)
            .ok_or_else(|| StorageError::Corrupted(format!("timestamp {millis} out of range")))?,
    })
}

pub(crate) fn database(error: impl std::fmt::Display) -> StorageError {
    StorageError::Database(error.to_string())
}

fn corrupted(error: impl std::fmt::Display) -> StorageError {
    StorageError::Corrupted(error.to_string())
}
