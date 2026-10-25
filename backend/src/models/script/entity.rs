use serde::{Deserialize, Serialize};

pub const MODEL_NAME: &str = "yaniko:script";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entity {
    pub session_id: String,
    pub source: String,
}
