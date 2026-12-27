//! 应用层错误。

use cac_domain::{AgentError, DomainError, SessionId, StorageError};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Agent(#[from] AgentError),
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error(transparent)]
    Domain(#[from] DomainError),
    #[error("session {0} is not being watched")]
    NotWatched(SessionId),
    #[error("session {0} was not interrupted by an error")]
    NotInterrupted(SessionId),
}
