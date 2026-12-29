//! 终端输出格式。

use cac_domain::{AgentModel, RecoveryStats, SessionOverview, Settings, Task, TaskEvent};
use cac_ipc::StatusReply;
use chrono::{DateTime, Local, Utc};
use serde::Serialize;

use crate::CliError;

/// 显示的 ID 长度。Codex 的 ID 前段为时间戳，过短容易重复。
const ID_CHARS: usize = 18;

/// 按选项输出 JSON 或格式化文本。
pub fn show<T: Serialize>(json: bool, value: &T, text: impl FnOnce(&T)) -> Result<(), CliError> {
    if json {
        println!("{}", serde_json::to_string_pretty(value)?);
    } else {
        text(value);
    }
    Ok(())
}

pub fn status(status: &StatusReply) {
    println!("service   {} (recovery {})", status.version, on_off(status.enabled));
    println!("codex     {}", status.codex_version.as_deref().unwrap_or("not connected"));
    if let Some(usage) = &status.usage {
        let verdict = match usage.allowed {
            Some(true) => "available",
            Some(false) => "exhausted",
            None => "unknown",
        };
        println!("usage     {verdict}{}", plan(usage.plan.as_deref()));
        for window in &usage.windows {
            let length = window.duration_minutes.map_or_else(|| "window".to_owned(), duration);
            let reset = window.resets_at.map_or_else(|| "unknown".to_owned(), time);
            println!("  {length:<7} {:>3}% used, resets {reset}", window.used_percent);
        }
    }
    if let Some(hold) = status.hold {
        println!("on hold   {hold}");
    }
    if let Some(error) = &status.last_error {
        println!("problem   {error}");
    }
}

pub fn sessions(sessions: &[SessionOverview]) {
    if sessions.is_empty() {
        println!("No sessions.");
    }
    for session in sessions {
        let mark = if session.watched { "*" } else { " " };
        let state = session.failure.map_or_else(|| "-".to_owned(), |failure| failure.to_string());
        let summary = &session.summary;
        println!("{mark} {}  {state:<22} {}", short(summary.id.as_str()), summary.title);
    }
}

pub fn tasks(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("Nothing is being watched. Use `watch <session>` to add one.");
    }
    for task in tasks {
        let mut details = Vec::new();
        details.extend(task.failure.map(|failure| failure.to_string()));
        details.extend(task.next_check_at.map(|at| format!("next check {}", time(at))));
        details.extend(task.last_error.clone());
        println!(
            "{}  {:<15} {}  {}",
            short(task.session_id.as_str()),
            task.state.as_str(),
            task.title,
            details.join(", ")
        );
    }
}

pub fn events(events: &[TaskEvent]) {
    // 仓库按从新到旧返回，终端中按时间顺序阅读更自然。
    for event in events.iter().rev() {
        println!(
            "{}  {}  {}",
            time(event.created_at),
            short(event.session_id.as_str()),
            event.kind
        );
    }
}

pub fn models(models: &[AgentModel]) {
    for model in models {
        println!("{:<22} {}", model.id, model.name);
    }
}

pub fn stats(stats: &RecoveryStats) {
    println!("Last 30 days: {} recovered, {} unresolved", stats.recovered, stats.unresolved);
    for item in &stats.interruptions {
        println!("  {:>4}  {}", item.count, item.category);
    }
}

pub fn settings(settings: &Settings) {
    if let Ok(serde_json::Value::Object(values)) = serde_json::to_value(settings) {
        for (key, value) in values {
            println!("{key:<22} {value}");
        }
    }
}

fn short(id: &str) -> String {
    id.chars().take(ID_CHARS).collect()
}

fn time(at: DateTime<Utc>) -> String {
    at.with_timezone(&Local).format("%m-%d %H:%M:%S").to_string()
}

fn duration(minutes: i64) -> String {
    if minutes % 1440 == 0 { format!("{}d", minutes / 1440) } else { format!("{}h", minutes / 60) }
}

fn plan(plan: Option<&str>) -> String {
    plan.map(|plan| format!(" ({plan})")).unwrap_or_default()
}

fn on_off(enabled: bool) -> &'static str {
    if enabled { "on" } else { "off" }
}
