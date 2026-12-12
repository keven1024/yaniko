use std::error::Error;

use sea_orm::{ActiveModelTrait, EntityTrait, Set};

use crate::{
    schema::script::{ActiveModel, Entity, Model},
    utils::get_db,
};

pub async fn create(session_id: &str, source: &str) -> Result<Model, Box<dyn Error + Send + Sync>> {
    ActiveModel {
        id: Set(nanoid::nanoid!(10)),
        session_id: Set(session_id.to_owned()),
        source: Set(source.to_owned()),
        created_at: Set(chrono::Utc::now()),
    }
    .insert(&get_db()?)
    .await
    .map_err(Into::into)
}

pub async fn get_by_id(id: &str) -> Result<Option<Model>, Box<dyn Error + Send + Sync>> {
    Entity::find()
        .find_by_id(id)
        .one(&get_db()?)
        .await
        .map_err(Into::into)
}
