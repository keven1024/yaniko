use crate::infra::{DB, DbResult};

use sea_orm::{Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect};

use crate::{config::get_config, domain::prefix::Model, schema::prefix};

pub struct PrefixRepo<'a> {
    conn: &'a DB,
}

impl<'a> PrefixRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub async fn create(&self, session_id: &str) -> DbResult<Option<Model>> {
        let config = &get_config().prefix;
        super::insert_with_limit(
            self.conn,
            prefix::ActiveModel::default(),
            session_id,
            prefix::Column::SessionId,
            prefix::Column::CreatedAt,
            config.expiration,
            config.max,
        )
        .await
        .map(|row| row.map(Into::into))
    }

    pub async fn list(
        &self,
        where_condition: Condition,
        offset: u64,
        limit: u64,
    ) -> DbResult<Vec<Model>> {
        prefix::Entity::find()
            .filter(where_condition)
            .filter(super::unexpired(
                prefix::Column::CreatedAt,
                get_config().prefix.expiration,
            ))
            .order_by_desc(prefix::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.conn.get()?)
            .await
            .map(|models| models.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    }

    pub async fn delete_many(&self, where_condition: Condition) -> DbResult<u64> {
        Ok(prefix::Entity::delete_many()
            .filter(where_condition)
            .exec(&self.conn.get()?)
            .await?
            .rows_affected)
    }

    pub async fn delete(&self, prefix: String, where_condition: Condition) -> DbResult<bool> {
        Ok(prefix::Entity::delete_by_id(prefix)
            .filter(where_condition)
            .exec(&self.conn.get()?)
            .await?
            .rows_affected
            > 0)
    }
}
