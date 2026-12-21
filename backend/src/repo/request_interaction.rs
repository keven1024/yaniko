use crate::infra::{DB, DbResult};
use crate::{domain::request_interaction::Model, schema::request_interaction};
use sea_orm::{ActiveModelTrait, Set};

pub struct RequestInteractionRepo<'a> {
    conn: &'a DB,
}

impl<'a> RequestInteractionRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub async fn create(&self, model: Model) -> DbResult<Model> {
        return Ok(request_interaction::ActiveModel {
            request_log_id: Set(model.request_log_id),
            direction: Set(model.direction.into()),
            payload: Set(model.payload),
            ..Default::default()
        }
        .insert(&self.conn.get()?)
        .await?
        .into());
    }
}
