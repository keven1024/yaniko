use crate::infra::{DB, DbResult};
use crate::{
    domain::request_interaction::Model,
    schema::request_interaction,
    utils::{timestamp_or_now, uuid_or_new},
};
use sea_orm::Set;

pub struct RequestInteractionRepo<'a> {
    conn: &'a DB,
}

impl<'a> RequestInteractionRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub async fn create_many(&self, models: Vec<Model>) -> DbResult<()> {
        super::insert_many(
            self.conn,
            models
                .into_iter()
                .map(|model| request_interaction::ActiveModel {
                    id: Set(uuid_or_new(model.id)),
                    created_at: Set(timestamp_or_now(model.created_at)),
                    request_log_id: Set(model.request_log_id),
                    direction: Set(model.direction.into()),
                    payload: Set(model.payload),
                    ..Default::default()
                }),
        )
        .await
    }
}
