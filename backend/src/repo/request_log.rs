use std::error::Error;

use sea_orm::entity::prelude::Uuid;
use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, Order, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect, Set,
};

use crate::{
    config::get_config,
    domain::request_log::Model,
    schema::{request_interaction, request_log},
    utils::get_db,
};

pub async fn create(model: Model) -> Result<Model, Box<dyn Error + Send + Sync>> {
    request_log::ActiveModel {
        session_id: Set(model.session_id),
        method: Set(model.method),
        protocol: Set(model.protocol.into()),
        status: Set(model.status),
        outcome: Set(model.outcome.map(Into::into)),
        duration: Set(model.duration),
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

pub async fn update(
    model: Model,
    where_condition: Condition,
) -> Result<(), Box<dyn Error + Send + Sync>> {
    if model.duration.is_none() && model.outcome.is_none() {
        return Ok(());
    }
    request_log::Entity::update_many()
        .set(request_log::ActiveModel {
            duration: model.duration.map_or(sea_orm::NotSet, |v| Set(Some(v))),
            outcome: model
                .outcome
                .map_or(sea_orm::NotSet, |v| Set(Some(v.into()))),
            ..Default::default()
        })
        .filter(where_condition)
        .filter(super::unexpired(
            request_log::Column::CreatedAt,
            get_config().expiration.log,
        ))
        .exec(&get_db()?)
        .await?;
    Ok(())
}

pub async fn get_by_id(
    id: Uuid,
    where_condition: Condition,
) -> Result<Option<Model>, Box<dyn Error + Send + Sync>> {
    Ok(request_log::Entity::find_by_id(id)
        .filter(super::unexpired(
            request_log::Column::CreatedAt,
            get_config().expiration.log,
        ))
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
    let query = request_log::Entity::find()
        .filter(where_condition)
        .filter(super::unexpired(
            request_log::Column::CreatedAt,
            get_config().expiration.log,
        ));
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
