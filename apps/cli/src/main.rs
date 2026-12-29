//! 命令行客户端。所有操作都交给后台服务完成。

mod args;
mod commands;
mod output;
mod resolve;
mod service;

use std::process::ExitCode;

use cac_ipc::IpcError;
use cac_platform::{AutostartError, LaunchError, PathError};
use clap::Parser;
use thiserror::Error;

use crate::args::Cli;

/// 命令行可能遇到的错误，文本会直接展示给用户。
#[derive(Debug, Error)]
pub enum CliError {
    #[error("{0}")]
    Ipc(#[from] IpcError),
    #[error(transparent)]
    Launch(#[from] LaunchError),
    #[error(transparent)]
    Autostart(#[from] AutostartError),
    #[error(transparent)]
    Path(#[from] PathError),
    #[error("cannot encode the output: {0}")]
    Encode(#[from] serde_json::Error),
    #[error("no session matches \"{0}\"")]
    NoMatch(String),
    #[error("\"{0}\" matches several sessions, use more characters of the ID")]
    Ambiguous(String),
    #[error("unknown setting \"{0}\", run `config` to list them")]
    UnknownSetting(String),
    #[error("invalid value for {key}: {reason}")]
    InvalidValue { key: String, reason: serde_json::Error },
    #[error("the background service did not start, see {0}")]
    StartTimeout(String),
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match commands::run(cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            if matches!(error, CliError::Ipc(IpcError::NotRunning)) {
                eprintln!("hint: run `codex-auto-continue start` first");
            }
            ExitCode::FAILURE
        }
    }
}
