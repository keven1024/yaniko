use crate::{domain::request_interaction::Model, infra::get_db, schema::request_interaction};
use sea_orm::{ActiveModelTrait, Set};
use std::error::Error;

pub async fn create(model: Model) -> Result<Model, Box<dyn Error + Send + Sync>> {
    return Ok(request_interaction::ActiveModel {
        request_log_id: Set(model.request_log_id),
        direction: Set(model.direction.into()),
        payload: Set(model.payload),
        ..Default::default()
    }
    .insert(&get_db()?)
    .await?
    .into());
}
