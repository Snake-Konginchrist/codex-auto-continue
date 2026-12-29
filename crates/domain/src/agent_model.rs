//! 客户端可以使用的模型。

use serde::{Deserialize, Serialize};

/// 当前账号可以使用的一个模型。可用范围随账号与套餐变化，因此总是向客户端查询。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentModel {
    pub id: String,
    /// 展示给用户的名称。
    pub name: String,
}
