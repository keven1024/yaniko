use sea_orm::ActiveValue::Set;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(16))")]
pub enum Protocol {
    #[sea_orm(string_value = "http")]
    Http,
    #[sea_orm(string_value = "sse")]
    Sse,
    #[sea_orm(string_value = "websocket")]
    WebSocket,
    #[sea_orm(string_value = "grpc")]
    Grpc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, EnumIter, DeriveActiveEnum, Serialize, Deserialize)]
#[sea_orm(rs_type = "String", db_type = "String(StringLen::N(16))")]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    #[sea_orm(string_value = "completed")]
    Completed,
    #[sea_orm(string_value = "aborted")]
    Aborted,
    #[sea_orm(string_value = "failed")]
    Failed,
}

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "request_log")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(indexed)]
    pub session_id: String,
    #[sea_orm(indexed)]
    pub method: String,
    #[sea_orm(indexed)]
    pub protocol: Protocol,
    #[sea_orm(indexed)]
    pub status: u16,
    #[sea_orm(indexed)]
    pub outcome: Option<Outcome>,
    /// 服务端处理耗时（毫秒），进行中或未记录时为 None。
    pub duration: Option<f64>,
    #[sea_orm(indexed)]
    pub path: String,
    pub ip: String,
    pub payload: Option<Json>,
    #[sea_orm(indexed)]
    pub created_at: i64,
    #[sea_orm(has_many)]
    pub interactions: HasMany<super::request_interaction::Entity>,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.id.is_not_set() {
            self.id = Set(Uuid::new_v4());
        }
        if insert && self.created_at.is_not_set() {
            self.created_at = Set(ChronoUtc::now().timestamp_millis());
        }
        Ok(self)
    }
}
