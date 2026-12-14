use super::entity::Model;

impl From<crate::schema::prefix::Model> for Model {
    fn from(model: crate::schema::prefix::Model) -> Self {
        Self {
            prefix: model.prefix,
            session_id: model.session_id,
            created_at: model.created_at,
        }
    }
}
