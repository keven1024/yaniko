use std::error::Error;

use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::{domain::script::Model, schema::script, utils::get_db};

pub async fn create(session_id: &str, source: &str) -> Result<Model, Box<dyn Error + Send + Sync>> {
    script::ActiveModel {
        id: Set(nanoid::nanoid!(10)),
        session_id: Set(session_id.to_owned()),
        source: Set(source.to_owned()),
        ..Default::default()
    }
    .insert(&get_db()?)
    .await
    .map(Into::into)
    .map_err(Into::into)
}

pub async fn get_by_id(id: &str) -> Result<Option<Model>, Box<dyn Error + Send + Sync>> {
    script::Entity::find_by_id(id)
        .one(&get_db()?)
        .await
        .map(|model| model.map(Into::into))
        .map_err(Into::into)
}

pub async fn list(
    where_condition: Condition,
    offset: u64,
    limit: u64,
) -> Result<Vec<Model>, Box<dyn Error + Send + Sync>> {
    script::Entity::find()
        .filter(where_condition)
        .order_by_desc(script::Column::CreatedAt)
        .offset(offset)
        .limit(limit)
        .all(&get_db()?)
        .await
        .map(|models| models.into_iter().map(Into::into).collect())
        .map_err(Into::into)
}
