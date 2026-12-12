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

#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "request_log")]
pub struct Model {
    #[sea_orm(primary_key)]
    pub id: i64,
    #[sea_orm(indexed)]
    pub session_id: String,
    #[sea_orm(indexed)]
    pub method: String,
    #[sea_orm(indexed)]
    pub protocol: Protocol,
    #[sea_orm(indexed)]
    pub status: u16,
    #[sea_orm(indexed)]
    pub path: String,
    pub ip: String,
    pub payload: Json,
    #[sea_orm(indexed)]
    #[sea_orm(default_expr = "Expr::current_timestamp()")]
    pub created_at: DateTimeUtc,
    #[sea_orm(has_many)]
    pub interactions: HasMany<super::request_interaction::Entity>,
}

impl ActiveModelBehavior for ActiveModel {}
