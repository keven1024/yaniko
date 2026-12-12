use sea_orm::entity::prelude::DateTimeUtc;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub id: String,
    pub session_id: String,
    pub source: String,
    pub created_at: DateTimeUtc,
}
