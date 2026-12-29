//! 协议数据到领域模型的转换，集中处理 Codex 特有的取值。

use cac_domain::{
    AgentModel, FailureCategory, Goal, GoalStatus, SessionId, SessionSummary, Turn, TurnOutcome,
    UsageSnapshot, UsageWindow,
};
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::protocol::{
    GoalStatusWire, GoalWire, ModelWire, RateLimitsResponse, ThreadWire, TurnStatusWire, TurnWire,
    WindowWire,
};

/// 列表中标题的最大字符数。
const TITLE_CHARS: usize = 80;

/// 从 `客户端名/0.180.0 (系统信息)` 形式的标识中取出版本号，格式不符时原样返回。
pub(crate) fn version(user_agent: &str) -> String {
    user_agent
        .split_once('/')
        .and_then(|(_, rest)| rest.split_whitespace().next())
        .unwrap_or(user_agent)
        .to_owned()
}

pub(crate) fn model(model: ModelWire) -> AgentModel {
    AgentModel { id: model.model, name: model.display_name }
}

pub(crate) fn summary(thread: ThreadWire) -> SessionSummary {
    let title = thread.name.filter(|name| !name.trim().is_empty()).unwrap_or(thread.preview);
    let first_line = title.lines().find(|line| !line.trim().is_empty()).unwrap_or_default();
    let origin = thread
        .originator
        .or_else(|| thread.source.as_str().map(str::to_owned))
        .unwrap_or_else(|| "unknown".to_owned());
    SessionSummary {
        id: SessionId::new(thread.id),
        title: first_line.trim().chars().take(TITLE_CHARS).collect(),
        cwd: thread.cwd,
        origin,
        updated_at: timestamp(thread.updated_at),
    }
}

pub(crate) fn turn(wire: TurnWire) -> Turn {
    let outcome = match wire.status {
        TurnStatusWire::Completed => TurnOutcome::Completed,
        TurnStatusWire::Interrupted => TurnOutcome::Interrupted,
        TurnStatusWire::InProgress => TurnOutcome::InProgress,
        TurnStatusWire::Failed => TurnOutcome::Failed(
            wire.error.map_or(FailureCategory::Unknown, |error| failure(&error.codex_error_info)),
        ),
    };
    Turn { id: wire.id, outcome, started_at: wire.started_at.map(timestamp) }
}

/// 根据结构化错误码分类。不解析面向用户的错误文本，因为文本会随语言和版本变化。
///
/// 错误码可能是字符串，也可能是 `{"名称": {"httpStatusCode": 502}}` 形式的对象。
pub(crate) fn failure(info: &Value) -> FailureCategory {
    let (code, status) = match info {
        Value::String(code) => (code.as_str(), None),
        Value::Object(map) => match map.iter().next() {
            Some((code, detail)) => {
                (code.as_str(), detail.get("httpStatusCode").and_then(Value::as_u64))
            }
            None => return FailureCategory::Unknown,
        },
        _ => return FailureCategory::Unknown,
    };
    match code {
        "usageLimitExceeded" => FailureCategory::QuotaExhausted,
        "rateLimitExceeded" => FailureCategory::RateLimited,
        "serverOverloaded" | "internalServerError" | "flexUnavailable" => {
            FailureCategory::ServerError
        }
        "httpConnectionFailed"
        | "responseStreamConnectionFailed"
        | "responseStreamDisconnected"
        | "responseTooManyFailedAttempts" => http_failure(status),
        "sessionBudgetExceeded"
        | "apiKeySpendLimitExceeded"
        | "projectSpendLimitExceeded"
        | "organizationSpendLimitExceeded"
        | "gatewaySpendLimitExceeded" => FailureCategory::SpendLimit,
        "unauthorized" => FailureCategory::Authentication,
        "contextWindowExceeded" => FailureCategory::ContextWindow,
        "cyberPolicy"
        | "bioPolicy"
        | "misalignmentPolicyViolation"
        | "policyCapacityUnavailable"
        | "inferenceHookDenied"
        | "tooManyDenials" => FailureCategory::PolicyBlocked,
        "badRequest" | "modelNotFound" => FailureCategory::InvalidRequest,
        _ => FailureCategory::Unknown,
    }
}

/// 没有状态码说明连接未建立或中途断开，属于网络问题。
fn http_failure(status: Option<u64>) -> FailureCategory {
    match status {
        None | Some(408 | 200..=299) => FailureCategory::Network,
        Some(429) => FailureCategory::RateLimited,
        Some(401 | 403) => FailureCategory::Authentication,
        Some(500..=599) => FailureCategory::ServerError,
        Some(_) => FailureCategory::InvalidRequest,
    }
}

pub(crate) fn goal(wire: GoalWire) -> Goal {
    let status = match wire.status {
        GoalStatusWire::Active => GoalStatus::Active,
        GoalStatusWire::Paused => GoalStatus::Paused,
        GoalStatusWire::Blocked => GoalStatus::Blocked,
        GoalStatusWire::UsageLimited => GoalStatus::UsageLimited,
        GoalStatusWire::BudgetLimited => GoalStatus::BudgetLimited,
        GoalStatusWire::Complete => GoalStatus::Complete,
    };
    Goal { objective: wire.objective, status, updated_at: timestamp(wire.updated_at) }
}

pub(crate) fn goal_status_name(status: GoalStatus) -> &'static str {
    match status {
        GoalStatus::Active => "active",
        GoalStatus::Paused => "paused",
        GoalStatus::Blocked => "blocked",
        GoalStatus::UsageLimited => "usageLimited",
        GoalStatus::BudgetLimited => "budgetLimited",
        GoalStatus::Complete => "complete",
    }
}

pub(crate) fn usage(response: RateLimitsResponse, now: DateTime<Utc>) -> UsageSnapshot {
    // 新版协议按计量项分组，`codex` 是套餐内额度；旧版只有单一视图。
    let limits = response
        .rate_limits_by_limit_id
        .and_then(|mut groups| groups.remove("codex"))
        .unwrap_or(response.rate_limits);
    UsageSnapshot {
        allowed: response.ordinary_usage_allowed,
        windows: [limits.primary, limits.secondary].into_iter().flatten().map(window).collect(),
        plan: limits.plan_type,
        fetched_at: now,
    }
}

fn window(wire: WindowWire) -> UsageWindow {
    UsageWindow {
        used_percent: wire.used_percent,
        duration_minutes: wire.window_duration_mins,
        resets_at: wire.resets_at.map(timestamp),
    }
}

/// 协议使用秒级时间戳。超出范围的异常值按纪元处理，不让单个会话影响整体扫描。
fn timestamp(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(seconds, 0).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn extracts_the_version_number() {
        assert_eq!(version("cac/0.180.0-alpha.5 (Mac OS) x (cac; 1)"), "0.180.0-alpha.5");
        assert_eq!(version("strange"), "strange");
    }

    #[test]
    fn classifies_structured_error_codes() {
        let cases = [
            (json!("usageLimitExceeded"), FailureCategory::QuotaExhausted),
            (json!("serverOverloaded"), FailureCategory::ServerError),
            (json!("cyberPolicy"), FailureCategory::PolicyBlocked),
            (json!("gatewaySpendLimitExceeded"), FailureCategory::SpendLimit),
            (json!({"responseStreamDisconnected": {}}), FailureCategory::Network),
            (
                json!({"httpConnectionFailed": {"httpStatusCode": 502}}),
                FailureCategory::ServerError,
            ),
            (
                json!({"responseTooManyFailedAttempts": {"httpStatusCode": 429}}),
                FailureCategory::RateLimited,
            ),
            (json!("somethingNew"), FailureCategory::Unknown),
            (json!(null), FailureCategory::Unknown),
        ];
        for (info, expected) in cases {
            assert_eq!(failure(&info), expected, "{info}");
        }
    }
}
