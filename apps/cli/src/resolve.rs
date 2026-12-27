//! 把用户输入的 ID 前缀解析为完整的会话 ID。

use cac_domain::{SessionId, SessionOverview, Task};
use cac_ipc::{IpcClient, Request};

use crate::CliError;

/// 完整的会话 ID 是 36 个字符的 UUID。
const FULL_ID_LENGTH: usize = 36;

/// 解析会话。前缀必须唯一匹配，不会在多个结果中自行挑选。
pub async fn session(client: &IpcClient, input: &str) -> Result<SessionId, CliError> {
    // 完整 ID 直接使用，这样也能操作不在最近列表中的旧会话。
    if input.len() == FULL_ID_LENGTH {
        return Ok(SessionId::new(input));
    }
    let sessions: Vec<SessionOverview> = client.call(&Request::Sessions).await?;
    let tasks: Vec<Task> = client.call(&Request::Tasks).await?;
    let candidates = sessions
        .into_iter()
        .map(|session| session.summary.id)
        .chain(tasks.into_iter().map(|task| task.session_id));
    unique_match(candidates, input)
}

fn unique_match(
    candidates: impl Iterator<Item = SessionId>,
    input: &str,
) -> Result<SessionId, CliError> {
    let mut matches: Vec<_> = candidates.filter(|id| id.as_str().starts_with(input)).collect();
    matches.sort();
    matches.dedup();
    match matches.as_slice() {
        [] => Err(CliError::NoMatch(input.to_owned())),
        [only] => Ok(only.clone()),
        _ => Err(CliError::Ambiguous(input.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefix_must_be_unique() {
        let ids = || ["abc1", "abc2", "xyz", "xyz"].into_iter().map(SessionId::new);
        assert_eq!(unique_match(ids(), "xyz").unwrap(), SessionId::new("xyz"));
        assert!(matches!(unique_match(ids(), "abc"), Err(CliError::Ambiguous(_))));
        assert!(matches!(unique_match(ids(), "q"), Err(CliError::NoMatch(_))));
    }
}
