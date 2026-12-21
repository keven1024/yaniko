use std::error::Error;

use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::{config::get_config, domain::prefix::Model, infra::get_db, schema::prefix};

pub async fn create(session_id: &str) -> Result<Model, Box<dyn Error + Send + Sync>> {
    prefix::ActiveModel {
        session_id: Set(session_id.to_owned()),
        ..Default::default()
    }
    .insert(&get_db()?)
    .await
    .map(Into::into)
    .map_err(Into::into)
}

pub async fn list(
    where_condition: Condition,
    offset: u64,
    limit: u64,
) -> Result<Vec<Model>, Box<dyn Error + Send + Sync>> {
    prefix::Entity::find()
        .filter(where_condition)
        .filter(super::unexpired(
            prefix::Column::CreatedAt,
            get_config().prefix.expiration,
        ))
        .order_by_desc(prefix::Column::CreatedAt)
        .offset(offset)
        .limit(limit)
        .all(&get_db()?)
        .await
        .map(|models| models.into_iter().map(Into::into).collect())
        .map_err(Into::into)
}

pub async fn delete(
    prefix: String,
    where_condition: Condition,
) -> Result<bool, Box<dyn Error + Send + Sync>> {
    Ok(prefix::Entity::delete_by_id(prefix)
        .filter(where_condition)
        .exec(&get_db()?)
        .await?
        .rows_affected
        > 0)
}
