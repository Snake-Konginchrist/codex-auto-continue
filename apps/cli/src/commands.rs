//! 各子命令的执行。

use cac_domain::{
    AgentModel, RecoveryStats, SessionId, SessionOverview, Settings, Task, TaskEvent,
};
use cac_ipc::{IpcClient, Request, StatusReply, TaskPatch};
use cac_platform::AppPaths;
use serde_json::Value;

use crate::args::{Cli, Command};
use crate::{CliError, output, resolve, service};

pub async fn run(cli: Cli) -> Result<(), CliError> {
    let paths = AppPaths::resolve()?;
    let client = IpcClient::new(paths.ipc_endpoint());
    let json = cli.json;
    match cli.command {
        Command::Start => service::start(&client, &paths).await,
        Command::Stop => service::stop(&client).await,
        Command::Autostart(command) => service::autostart(command, &client).await,
        Command::Status => {
            let status: StatusReply = client.call(&Request::Status).await?;
            output::show(json, &status, output::status)
        }
        Command::Sessions { interrupted } => {
            let mut sessions: Vec<SessionOverview> = client.call(&Request::Sessions).await?;
            sessions.retain(|session| !interrupted || session.failure.is_some());
            output::show(json, &sessions, |sessions| output::sessions(sessions))
        }
        Command::Tasks => {
            let tasks: Vec<Task> = client.call(&Request::Tasks).await?;
            output::show(json, &tasks, |tasks| output::tasks(tasks))
        }
        Command::Watch { sessions } => {
            for session in sessions {
                change(&client, json, &session, |session_id| Request::Watch { session_id }).await?;
            }
            Ok(())
        }
        Command::Unwatch { session } => {
            let session_id = resolve::session(&client, &session).await?;
            client.call::<Value>(&Request::Unwatch { session_id }).await?;
            println!("No longer watching.");
            Ok(())
        }
        Command::Pause { session } => {
            change(&client, json, &session, |session_id| Request::Pause { session_id }).await
        }
        Command::Unpause { session } => {
            change(&client, json, &session, |session_id| Request::Unpause { session_id }).await
        }
        Command::Recover { session } => {
            change(&client, json, &session, |session_id| Request::Recover { session_id }).await
        }
        Command::Set { session, message, priority } => {
            let patch = TaskPatch { message, priority };
            change(&client, json, &session, |session_id| Request::Configure { session_id, patch })
                .await
        }
        Command::Log { limit } => {
            let events: Vec<TaskEvent> = client.call(&Request::Events { limit }).await?;
            output::show(json, &events, |events| output::events(events))
        }
        Command::Models => {
            let models: Vec<AgentModel> = client.call(&Request::Models).await?;
            output::show(json, &models, |models| output::models(models))
        }
        Command::Stats => {
            let stats: RecoveryStats = client.call(&Request::Stats).await?;
            output::show(json, &stats, output::stats)
        }
        Command::TestNotification => {
            client.call::<Value>(&Request::TestNotification).await?;
            println!("The test notification was sent.");
            Ok(())
        }
        Command::Config { key, value } => config(&client, json, key.zip(value)).await,
    }
}

/// 执行一个作用于单个会话的命令，并显示任务的最新状态。
async fn change(
    client: &IpcClient,
    json: bool,
    session: &str,
    request: impl FnOnce(SessionId) -> Request,
) -> Result<(), CliError> {
    let id = resolve::session(client, session).await?;
    let task: Task = client.call(&request(id)).await?;
    output::show(json, &task, |task| output::tasks(std::slice::from_ref(task)))
}

async fn config(
    client: &IpcClient,
    json: bool,
    change: Option<(String, String)>,
) -> Result<(), CliError> {
    let mut settings: Settings = client.call(&Request::GetSettings).await?;
    if let Some((key, value)) = change {
        settings = client
            .call(&Request::SaveSettings {
                settings: Box::new(with_setting(&settings, &key, &value)?),
            })
            .await?;
    }
    output::show(json, &settings, output::settings)
}

/// 修改一项设置。借助序列化后的结构按名称修改，新增设置项时无需改动这里。
fn with_setting(settings: &Settings, key: &str, value: &str) -> Result<Settings, CliError> {
    let mut encoded = serde_json::to_value(settings)?;
    let slot = encoded.get_mut(key).ok_or_else(|| CliError::UnknownSetting(key.to_owned()))?;
    // 文本类设置始终按原文保存，否则内容为 `1` 的续跑消息会被误当作数字。
    let is_text = slot.is_string() || (slot.is_null() && value != "null");
    *slot = if is_text && value != "null" {
        Value::String(value.to_owned())
    } else {
        serde_json::from_str(value).unwrap_or_else(|_| Value::String(value.to_owned()))
    };
    serde_json::from_value(encoded)
        .map_err(|reason| CliError::InvalidValue { key: key.to_owned(), reason })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_changed_by_name() {
        let settings = Settings::default();
        assert!(with_setting(&settings, "auto_enroll", "true").unwrap().auto_enroll);
        assert_eq!(with_setting(&settings, "resume_message", "1").unwrap().resume_message, "1");
        let path = with_setting(&settings, "codex_path", "/a/codex").unwrap();
        assert!(path.codex_path.is_some());
        assert!(with_setting(&path, "codex_path", "null").unwrap().codex_path.is_none());
        assert!(matches!(with_setting(&settings, "nope", "1"), Err(CliError::UnknownSetting(_))));
        assert!(with_setting(&settings, "max_concurrent", "many").is_err());
    }
}
