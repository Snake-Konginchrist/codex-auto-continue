//! 中断原因分类。适配器负责把客户端的错误映射到这里，业务层只看分类。

use std::fmt;

use serde::{Deserialize, Serialize};

/// 一次执行失败的原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FailureCategory {
    /// 套餐内的使用额度耗尽，需要等待额度窗口重置。
    QuotaExhausted,
    /// 短时限流，稍后重试即可。
    RateLimited,
    /// 网络连接失败或响应流中断。
    Network,
    /// 服务端内部错误或过载。
    ServerError,
    /// 承载该任务的进程意外退出。仅用于由本工具自己启动的执行。
    HostTerminated,
    /// 达到消费上限。继续执行可能产生费用，必须由用户决定。
    SpendLimit,
    /// 登录失效或无权限。
    Authentication,
    /// 上下文超出模型限制，重试只会得到同样的结果。
    ContextWindow,
    /// 被内容或安全策略拦截，不得自动绕过。
    PolicyBlocked,
    /// 请求本身有误。
    InvalidRequest,
    /// 无法识别的原因。宁可停下来也不要盲目重试。
    Unknown,
}

impl FailureCategory {
    /// 是否可以在无人值守的情况下自动恢复。
    pub fn is_recoverable(self) -> bool {
        matches!(
            self,
            Self::QuotaExhausted
                | Self::RateLimited
                | Self::Network
                | Self::ServerError
                | Self::HostTerminated
        )
    }

    /// 是否需要等待额度恢复，而不是按退避时间重试。
    pub fn waits_for_quota(self) -> bool {
        self == Self::QuotaExhausted
    }
}

impl fmt::Display for FailureCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::QuotaExhausted => "usage limit reached",
            Self::RateLimited => "rate limited",
            Self::Network => "network failure",
            Self::ServerError => "server error",
            Self::HostTerminated => "host process exited",
            Self::SpendLimit => "spend limit reached",
            Self::Authentication => "authentication failed",
            Self::ContextWindow => "context window exceeded",
            Self::PolicyBlocked => "blocked by policy",
            Self::InvalidRequest => "invalid request",
            Self::Unknown => "unknown error",
        })
    }
}
