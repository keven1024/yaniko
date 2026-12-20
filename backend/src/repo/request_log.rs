use std::error::Error;

use sea_orm::entity::prelude::Uuid;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, ConnectionTrait, DatabaseConnection, DbBackend,
    DbErr, EntityTrait, ExprTrait, Order, PaginatorTrait, QueryFilter, QueryOrder, QuerySelect,
    Set,
    sea_query::{BinOper, Expr, LikeExpr},
};

use crate::{
    config::get_config,
    domain::request_log::Model,
    infra::get_db,
    schema::{prefix, request_interaction, request_log},
};

pub async fn visible_to(session_id: &str) -> Result<Condition, Box<dyn Error + Send + Sync>> {
    Ok(visibility_condition(&get_db()?, session_id).await?)
}

async fn visibility_condition(
    db: &DatabaseConnection,
    session_id: &str,
) -> Result<Condition, DbErr> {
    let prefixes = prefix::Entity::find()
        .select_only()
        .column(prefix::Column::Prefix)
        .filter(prefix::Column::SessionId.eq(session_id))
        .filter(super::unexpired(
            prefix::Column::CreatedAt,
            get_config().expiration.prefix,
        ))
        .into_tuple::<String>()
        .all(db)
        .await?;

    let mut condition = Condition::any().add(request_log::Column::SessionId.eq(session_id));
    for prefix in prefixes {
        let path = Expr::col((request_log::Entity, request_log::Column::Path));
        condition = condition
            .add(request_log::Column::Path.eq(format!("/{prefix}")))
            .add(match db.get_database_backend() {
                // SQLite 默认的 LIKE 无法对 BINARY 索引做范围查询。
                DbBackend::Sqlite => path.binary(BinOper::Custom("GLOB"), format!("/{prefix}/*")),
                _ => path
                    .like(LikeExpr::new(format!("/{}/%", prefix.replace('_', "!_"))).escape('!')),
            });
    }
    Ok(condition)
}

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
