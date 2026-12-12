use sea_orm::entity::prelude::{DateTimeUtc, Uuid};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Model {
    pub id: Uuid,
    pub request_log_id: Uuid,
    pub direction: Direction,
    pub payload: serde_json::Value,
    pub created_at: DateTimeUtc,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    #[default]
    Inbound,
    Outbound,
}
