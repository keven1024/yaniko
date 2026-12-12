use std::error::Error;

use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::{
    domain::request_log::Model,
    schema::request_log::{ActiveModel, Entity, Model as EntityModel, Protocol},
    utils::get_db,
};

pub async fn create(model: Model) -> Result<Model, Box<dyn Error + Send + Sync>> {
    ActiveModel {
        session_id: Set(model.session_id),
        method: Set(model.method),
        protocol: Set(model.protocol.into()),
        status: Set(model.status),
        path: Set(model.path),
        ip: Set(model.ip),
        payload: Set(model.payload),
        ..Default::default()
    }
    .insert(&get_db()?)
    .await
    .map(Into::into)
    .map_err(Into::into)
}

pub async fn get_by_id(id: i64) -> Result<Option<Model>, Box<dyn Error + Send + Sync>> {
    Ok(Entity::find_by_id(id)
        .find_with_related(crate::schema::request_interaction::Entity)
        .all(&get_db()?)
        .await?
        .into_iter()
        .next()
        .map(|(request_log, interactions)| {
            let mut model: Model = request_log.into();
            model.interactions = interactions.into_iter().map(Into::into).collect();
            model
        }))
}

pub async fn list(
    where_condition: Condition,
    offset: u64,
    limit: u64,
) -> Result<Vec<Model>, Box<dyn Error + Send + Sync>> {
    Entity::find()
        .filter(where_condition)
        .order_by_desc(crate::schema::request_log::Column::CreatedAt)
        .offset(offset)
        .limit(limit)
        .all(&get_db()?)
        .await
        .map(|models: Vec<EntityModel>| models.into_iter().map(Into::into).collect())
        .map_err(Into::into)
}
