use sea_orm::entity::prelude::{DateTimeUtc, Uuid};
use serde::{Deserialize, Serialize};

use crate::domain::request_interaction::entity::Model as InteractionModel;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: Uuid,
    pub session_id: String,
    pub method: String,
    pub protocol: Protocol,
    pub status: u16,
    pub path: String,
    pub ip: String,
    pub payload: serde_json::Value,
    #[serde(default)]
    pub interactions: Vec<InteractionModel>,
    pub created_at: DateTimeUtc,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Protocol {
    Http,
    Sse,
    WebSocket,
    Grpc,
}
