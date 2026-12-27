//! Windows：通过任务计划程序在登录时启动。

use std::path::Path;

use super::{AutostartError, run};

const TASK: &str = "CodexAutoContinue";

pub(super) fn enable(daemon: &Path) -> Result<(), AutostartError> {
    // 路径可能包含空格，任务计划程序要求在命令内部再加一层引号。
    let command = format!("\"{}\"", daemon.display());
    run(
        "schtasks",
        &["/Create", "/F", "/SC", "ONLOGON", "/RL", "LIMITED", "/TN", TASK, "/TR", &command],
    )?;
    run("schtasks", &["/Run", "/TN", TASK])
}

pub(super) fn disable() -> Result<(), AutostartError> {
    if !is_enabled()? {
        return Ok(());
    }
    // 任务可能没有在运行，此时停止失败属正常情况。
    let _ = run("schtasks", &["/End", "/TN", TASK]);
    run("schtasks", &["/Delete", "/F", "/TN", TASK])
}

pub(super) fn is_enabled() -> Result<bool, AutostartError> {
    match run("schtasks", &["/Query", "/TN", TASK]) {
        Ok(()) => Ok(true),
        // 查询不到任务时命令返回失败。
        Err(AutostartError::Command { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}
