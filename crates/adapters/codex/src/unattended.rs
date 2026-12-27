//! 无人值守时对审批类请求的答复。
//!
//! 本工具只负责让任务继续，不代替用户授权。所有审批一律拒绝，
//! Codex 会得知该操作未获批准，并自行决定改用其他做法还是停下。

use serde_json::{Value, json};

/// 为服务端发来的请求生成答复。
pub(crate) fn reply(id: &Value, method: &str) -> Value {
    match method {
        "item/commandExecution/requestApproval" | "item/fileChange/requestApproval" => {
            json!({ "id": id, "result": { "decision": "decline" } })
        }
        // 其余请求需要用户输入或特定界面能力，统一答复为不支持。
        _ => json!({
            "id": id,
            "error": { "code": -32000, "message": "unattended client cannot answer this request" }
        }),
    }
}
