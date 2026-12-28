//! 通知：在本机显示系统通知，并可推送到手机。
//!
//! 会话标题通常取自用户的第一句话，属于对话内容，因此只在本机显示；
//! 发送到外部的消息只包含结果与项目目录名。

mod format;
mod message;
mod push;

use cac_domain::{Notice, NoticeKind, Notifier, Settings};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NotifyError {
    #[error("cannot show a system notification: {0}")]
    Desktop(String),
    #[error("cannot send the push: {0}")]
    Push(String),
    #[error("turn on system notifications or set a push address first")]
    NothingEnabled,
}

const APP_NAME: &str = "Codex Auto Continue";

/// 按用户设置发送通知。
pub struct NotificationCenter {
    http: push::Client,
}

impl NotificationCenter {
    pub fn new() -> Result<Self, NotifyError> {
        Ok(Self { http: push::Client::new()? })
    }

    /// 发送测试通知，并把失败原因告诉用户。
    pub async fn test(&self, settings: &Settings) -> Result<(), NotifyError> {
        if !settings.notify_desktop && settings.push_url.is_none() {
            return Err(NotifyError::NothingEnabled);
        }
        // 飞书与钉钉的机器人可以要求消息包含关键词，附上应用名称便于用户设置为 Codex。
        send(&self.http, settings, None, APP_NAME, APP_NAME).await
    }
}

impl Notifier for NotificationCenter {
    fn notify(&self, settings: &Settings, notice: Notice) {
        let (http, settings) = (self.http.clone(), settings.clone());
        tokio::spawn(async move {
            let Notice { kind, title, project } = notice;
            if let Err(error) = send(&http, &settings, Some(kind), &title, &project).await {
                tracing::warn!(%error, "发送通知失败");
            }
        });
    }
}

/// 两种方式互不影响：一种失败时仍然尝试另一种，最后返回遇到的错误。
async fn send(
    http: &push::Client,
    settings: &Settings,
    kind: Option<NoticeKind>,
    title: &str,
    project: &str,
) -> Result<(), NotifyError> {
    let text = message::text(&settings.language, kind);
    let shown = if settings.notify_desktop { show(text, title).await } else { Ok(()) };
    let pushed = match &settings.push_url {
        Some(url) => http.send(url, text, project).await,
        None => Ok(()),
    };
    shown.and(pushed)
}

/// 系统接口可能阻塞，因此放到专用线程中调用。
async fn show(text: &'static str, title: &str) -> Result<(), NotifyError> {
    let title = title.to_owned();
    tokio::task::spawn_blocking(move || cac_platform::show_notification(text, &title))
        .await
        .map_err(|error| NotifyError::Desktop(error.to_string()))?
        .map_err(NotifyError::Desktop)
}
