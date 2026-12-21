use std::error::Error;

use sea_orm::{
    ActiveModelTrait, Condition, EntityTrait, QueryFilter, QueryOrder, QuerySelect, Set,
};

use crate::{config::get_config, domain::script::Model, infra::get_db, schema::script};

pub async fn create(
    session_id: &str,
    name: Option<String>,
    source: &str,
) -> Result<Model, Box<dyn Error + Send + Sync>> {
    script::ActiveModel {
        session_id: Set(session_id.to_owned()),
        name: Set(name),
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
        .filter(super::unexpired(
            script::Column::CreatedAt,
            get_config().script.expiration,
        ))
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
        .filter(super::unexpired(
            script::Column::CreatedAt,
            get_config().script.expiration,
        ))
        .order_by_desc(script::Column::CreatedAt)
        .offset(offset)
        .limit(limit)
        .all(&get_db()?)
        .await
        .map(|models| models.into_iter().map(Into::into).collect())
        .map_err(Into::into)
}

pub async fn update(
    model: Model,
    where_condition: Condition,
) -> Result<bool, Box<dyn Error + Send + Sync>> {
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
        .exec(&get_db()?)
        .await?;
    Ok(result.rows_affected > 0)
}
