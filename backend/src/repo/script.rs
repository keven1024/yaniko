use crate::infra::{DB, DbResult};

use sea_orm::{Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set};

use crate::{config::get_config, domain::script::Model, schema::script};

pub struct ScriptRepo<'a> {
    conn: &'a DB,
}

impl<'a> ScriptRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub async fn create(
        &self,
        session_id: &str,
        name: Option<String>,
        source: &str,
    ) -> DbResult<Option<Model>> {
        let config = &get_config().script;
        super::insert_with_limit(
            self.conn,
            script::ActiveModel {
                name: Set(name),
                source: Set(source.to_owned()),
                ..Default::default()
            },
            session_id,
            script::Column::SessionId,
            script::Column::CreatedAt,
            config.expiration,
            config.max,
        )
        .await
        .map(|row| row.map(Into::into))
    }

    pub async fn get_by_id(&self, id: &str) -> DbResult<Option<Model>> {
        script::Entity::find_by_id(id)
            .filter(super::unexpired(
                script::Column::CreatedAt,
                get_config().script.expiration,
            ))
            .one(&self.conn.get()?)
            .await
            .map(|model| model.map(Into::into))
            .map_err(Into::into)
    }

    pub async fn list(
        &self,
        where_condition: Condition,
        offset: u64,
        limit: u64,
    ) -> DbResult<Vec<Model>> {
        script::Entity::find()
            .filter(where_condition)
            .filter(super::unexpired(
                script::Column::CreatedAt,
                get_config().script.expiration,
            ))
            .order_by_desc(script::Column::CreatedAt)
            .offset(offset)
            .limit(limit)
            .all(&self.conn.get()?)
            .await
            .map(|models| models.into_iter().map(Into::into).collect())
            .map_err(Into::into)
    }

    pub async fn delete_many(&self, where_condition: Condition) -> DbResult<u64> {
        Ok(script::Entity::delete_many()
            .filter(where_condition)
            .exec(&self.conn.get()?)
            .await?
            .rows_affected)
    }

    pub async fn update(&self, model: Model, where_condition: Condition) -> DbResult<bool> {
        use sea_orm::ColumnTrait;
        let result = script::Entity::update_many()
            .set(script::ActiveModel {
                name: Set(model.name),
                source: Set(model.source),
                ..Default::default()
            })
            .filter(script::Column::Id.eq(model.id))
            .filter(where_condition)
            .filter(super::unexpired(
                script::Column::CreatedAt,
                get_config().script.expiration,
            ))
            .exec(&self.conn.get()?)
            .await?;
        Ok(result.rows_affected > 0)
    }
}
