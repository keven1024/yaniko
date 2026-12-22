use sea_orm::entity::prelude::Uuid;
use serde::{Deserialize, Serialize};

use crate::domain::request_interaction::entity::Model as InteractionModel;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: Uuid,
    pub session_id: String,
    pub method: String,
    pub protocol: Protocol,
    pub status: u16,
    /// 请求结束结果，进行中或未记录时为 None。
    pub outcome: Option<Outcome>,
    /// 服务端处理耗时（毫秒），进行中或未记录时为 None。
    pub duration: Option<f64>,
    pub path: String,
    pub ip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub payload: Option<serde_json::Value>,
    #[serde(default)]
    pub interactions: Vec<InteractionModel>,
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protocol {
    #[default]
    Http,
    Sse,
    WebSocket,
    Grpc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// 正常结束。
    Completed,
    /// 请求提前中断，原因未确定。
    Aborted,
    /// 服务端处理或生成响应时出错。
    Failed,
}
