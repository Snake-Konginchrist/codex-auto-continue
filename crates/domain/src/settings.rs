//! 用户设置。这里只定义取值与约束，读写文件由 config crate 负责。

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::active_hours::ActiveHours;
use crate::error::DomainError;
use crate::session::SessionId;

/// 全部可调参数。凡是可能随客户端版本或套餐变化的数值都放在这里，不写死在业务逻辑中。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    /// 总开关。关闭后仍会监视，但不会发起任何恢复。
    pub enabled: bool,
    /// 自动监视所有因可恢复原因中断的会话。默认关闭，由用户逐个选择。
    pub auto_enroll: bool,
    /// 自动监视只登记这段时间（小时）内更新过的会话，避免唤醒早已放弃的旧任务。
    pub auto_enroll_max_age_hours: u32,
    /// 默认的续跑消息。
    pub resume_message: String,
    /// 同时恢复的任务数上限，避免额度刚恢复就被瞬间耗尽。
    pub max_concurrent: usize,
    /// 单次中断的最大恢复尝试次数。
    pub max_attempts: u32,
    /// 检查会话状态的间隔（秒）。
    pub poll_interval_secs: u64,
    /// 额度未恢复时再次查询的最长间隔（秒）。
    pub quota_poll_secs: u64,
    /// 到达重置时间后额外等待的时间（秒），用于抵消时钟误差。
    pub reset_grace_secs: u64,
    /// 重试退避的起始时间与上限（秒）。
    pub backoff_base_secs: u64,
    pub backoff_max_secs: u64,
    /// 交给其他进程后，等待对方开始执行的最长时间（秒）。
    pub handoff_timeout_secs: u64,
    /// 手动指定 Codex 可执行文件；为空时自动查找。
    pub codex_path: Option<PathBuf>,
    /// 只在这段时间内自动恢复；为空表示不限制。
    pub active_hours: Option<ActiveHours>,
    /// 任一额度窗口的剩余比例低于该值时，不再自动恢复新的会话。0 表示不保留。
    pub reserve_percent: u8,
    /// 额度窗口尚未开始计时时，自动发送一条极短的消息使其开始。会消耗少量额度，默认关闭。
    pub keep_windows_open: bool,
    /// 上述消息发送到哪个会话；为空时使用不留记录的临时会话。
    pub keep_windows_session: Option<SessionId>,
    /// 只在这段时间内保持额度窗口；为空表示不限制。与自动恢复的时间段互不影响。
    pub keep_windows_hours: Option<ActiveHours>,
    /// 临时会话使用的模型；为空时使用 Codex 的默认模型。
    pub keep_windows_model: Option<String>,
    /// 保持额度窗口时发送的内容。内容并不重要，越短消耗越少。
    pub keep_windows_message: String,
    /// 有会话等待恢复或正在执行时，阻止电脑自动睡眠。
    pub keep_awake: bool,
    /// 在本机显示系统通知。
    pub notify_desktop: bool,
    /// 接收推送的地址，例如 Bark 或飞书机器人。其中通常含有密钥，不得写入日志。
    pub push_url: Option<String>,
    /// 通知使用的语言，以 BCP 47 标签表示。
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            auto_enroll: false,
            auto_enroll_max_age_hours: 168,
            resume_message: "继续".to_owned(),
            max_concurrent: 2,
            max_attempts: 8,
            poll_interval_secs: 30,
            quota_poll_secs: 300,
            reset_grace_secs: 30,
            backoff_base_secs: 30,
            backoff_max_secs: 1800,
            handoff_timeout_secs: 180,
            codex_path: None,
            active_hours: None,
            reserve_percent: 0,
            keep_windows_open: false,
            keep_windows_session: None,
            keep_windows_hours: None,
            keep_windows_model: None,
            keep_windows_message: "Reply with OK and nothing else.".to_owned(),
            keep_awake: false,
            notify_desktop: true,
            push_url: None,
            language: "en".to_owned(),
        }
    }
}

impl Settings {
    /// 校验取值范围。过于激进的配置会给服务端带来压力，因此设置下限。
    pub fn validate(&self) -> Result<(), DomainError> {
        let invalid = |field, reason: &str| {
            Err(DomainError::InvalidSetting { field, reason: reason.to_owned() })
        };
        if self.resume_message.trim().is_empty() {
            return invalid("resume_message", "must not be empty");
        }
        if self.keep_windows_message.trim().is_empty() {
            return invalid("keep_windows_message", "must not be empty");
        }
        if self.max_concurrent == 0 {
            return invalid("max_concurrent", "must be at least 1");
        }
        if self.max_attempts == 0 {
            return invalid("max_attempts", "must be at least 1");
        }
        if self.poll_interval_secs == 0 || self.quota_poll_secs == 0 {
            return invalid("poll_interval_secs", "intervals must be at least 1 second");
        }
        if self.backoff_base_secs == 0 || self.backoff_max_secs < self.backoff_base_secs {
            return invalid(
                "backoff_max_secs",
                "must not be smaller than backoff_base_secs, which must be positive",
            );
        }
        if self.reserve_percent > 90 {
            return invalid("reserve_percent", "must be between 0 and 90");
        }
        if self.push_url.as_deref().is_some_and(|url| !is_web_address(url)) {
            return invalid("push_url", "must start with https:// or http://");
        }
        Ok(())
    }
}

fn is_web_address(url: &str) -> bool {
    ["https://", "http://"].iter().any(|scheme| url.len() > scheme.len() && url.starts_with(scheme))
}
