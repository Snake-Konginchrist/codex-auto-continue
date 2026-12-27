//! 任务仓库的读写测试，使用真实的临时数据库文件。
#![allow(clippy::unwrap_used)]

use cac_domain::{
    EventKind, FailureCategory, SessionId, SessionSummary, Task, TaskEvent, TaskRepository,
    TaskState,
};
use cac_storage::SqliteRepository;
use chrono::{DateTime, Utc};

fn now() -> DateTime<Utc> {
    DateTime::from_timestamp(1_800_000_000, 0).unwrap()
}

fn task(id: &str) -> Task {
    let summary = SessionSummary {
        id: SessionId::new(id),
        title: "标题".into(),
        cwd: "/tmp".into(),
        origin: "test".into(),
        updated_at: now(),
    };
    Task::watch(&summary, now())
}

#[tokio::test]
async fn tasks_survive_reopening_the_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.db");
    let mut waiting = task("a");
    waiting.wait(FailureCategory::QuotaExhausted, now(), now()).unwrap();
    {
        let repository = SqliteRepository::open(&path).await.unwrap();
        repository.save(&task("a")).await.unwrap();
        repository.save(&waiting).await.unwrap();
    }
    let repository = SqliteRepository::open(&path).await.unwrap();
    let tasks = repository.list().await.unwrap();
    assert_eq!(tasks, vec![waiting]);
    assert_eq!(tasks[0].state, TaskState::WaitingQuota);
    assert!(repository.delete(&SessionId::new("a")).await.unwrap());
    assert!(!repository.delete(&SessionId::new("a")).await.unwrap());
}

#[tokio::test]
async fn higher_priority_tasks_come_first() {
    let dir = tempfile::tempdir().unwrap();
    let repository = SqliteRepository::open(&dir.path().join("test.db")).await.unwrap();
    let mut urgent = task("urgent");
    urgent.priority = 5;
    repository.save(&task("normal")).await.unwrap();
    repository.save(&urgent).await.unwrap();
    let ids: Vec<_> = repository.list().await.unwrap().into_iter().map(|t| t.session_id).collect();
    assert_eq!(ids, vec![SessionId::new("urgent"), SessionId::new("normal")]);
}

#[tokio::test]
async fn events_are_returned_newest_first() {
    let dir = tempfile::tempdir().unwrap();
    let repository = SqliteRepository::open(&dir.path().join("test.db")).await.unwrap();
    for attempts in [1, 2, 3] {
        let event = TaskEvent {
            session_id: SessionId::new("a"),
            kind: EventKind::GaveUp { attempts },
            created_at: now(),
        };
        repository.append_event(&event).await.unwrap();
    }
    let events = repository.recent_events(2).await.unwrap();
    let kinds: Vec<_> = events.into_iter().map(|event| event.kind).collect();
    assert_eq!(kinds, vec![EventKind::GaveUp { attempts: 3 }, EventKind::GaveUp { attempts: 2 }]);
}
