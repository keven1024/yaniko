use std::error::Error;

use sea_orm::entity::prelude::Uuid;
use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

use crate::{
    domain::request_log::Model,
    schema::{request_interaction, request_log},
    utils::get_db,
};

pub async fn create(model: Model) -> Result<Model, Box<dyn Error + Send + Sync>> {
    request_log::ActiveModel {
        id: if model.id.is_nil() {
            sea_orm::NotSet
        } else {
            Set(model.id)
        },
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

pub async fn get_by_id(
    id: Uuid,
    where_condition: Condition,
) -> Result<Option<Model>, Box<dyn Error + Send + Sync>> {
    Ok(request_log::Entity::find_by_id(id)
        .filter(where_condition)
        .find_with_related(request_interaction::Entity)
        .order_by_asc(request_interaction::Column::CreatedAt)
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
    sort: request_log::Column,
    order: Order,
    offset: u64,
    limit: u64,
) -> Result<(Vec<Model>, u64), Box<dyn Error + Send + Sync>> {
    let db = get_db()?;
    let query = request_log::Entity::find().filter(where_condition);
    let total = query.clone().count(&db).await?;
    let logs = query
        .order_by(sort, order)
        .order_by_desc(request_log::Column::Id)
        .offset(offset)
        .limit(limit)
        .all(&db)
        .await?;
    Ok((logs.into_iter().map(Into::into).collect(), total))
}
