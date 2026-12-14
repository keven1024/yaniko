use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Model {
    pub prefix: String,
    pub session_id: String,
    pub created_at: i64,
}
