use sea_orm::ActiveValue::Set;
use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

/// 前缀与 session 的映射，一个前缀只归属一个 session。
#[sea_orm::model]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, DeriveEntityModel)]
#[sea_orm(table_name = "prefix")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub prefix: String,
    #[sea_orm(indexed)]
    pub session_id: String,
    #[sea_orm(indexed)]
    pub created_at: i64,
}

#[async_trait::async_trait]
impl ActiveModelBehavior for ActiveModel {
    async fn before_save<C>(mut self, _db: &C, insert: bool) -> Result<Self, DbErr>
    where
        C: ConnectionTrait,
    {
        if insert && self.prefix.is_not_set() {
            self.prefix = Set(nanoid::nanoid!(10));
        }
        if insert && self.created_at.is_not_set() {
            self.created_at = Set(ChronoUtc::now().timestamp_millis());
        }
        Ok(self)
    }
}
