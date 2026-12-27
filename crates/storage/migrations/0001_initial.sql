-- 任务表：每个会话至多一条记录。结构化的嵌套字段以 JSON 保存。
CREATE TABLE tasks (
    session_id TEXT PRIMARY KEY NOT NULL,
    state      TEXT NOT NULL,
    priority   INTEGER NOT NULL DEFAULT 0,
    updated_at INTEGER NOT NULL,
    payload    TEXT NOT NULL
);

CREATE INDEX idx_tasks_state ON tasks (state);

-- 日志表：只追加，旧记录由程序定期清理。
CREATE TABLE events (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    kind       TEXT NOT NULL,
    created_at INTEGER NOT NULL
);
