use super::entity::Model;

impl From<crate::schema::script::Model> for Model {
    fn from(model: crate::schema::script::Model) -> Self {
        Self {
            id: model.id,
            session_id: model.session_id,
            name: model.name,
            source: model.source,
            created_at: model.created_at,
        }
    }
}
