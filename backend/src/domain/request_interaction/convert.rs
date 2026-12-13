use super::entity::{Direction, Model};

impl From<crate::schema::request_interaction::Model> for Model {
    fn from(model: crate::schema::request_interaction::Model) -> Self {
        Self {
            id: model.id,
            request_log_id: model.request_log_id,
            direction: model.direction.into(),
            payload: model.payload,
            created_at: model.created_at,
        }
    }
}

impl From<crate::schema::request_interaction::Direction> for Direction {
    fn from(direction: crate::schema::request_interaction::Direction) -> Self {
        match direction {
            crate::schema::request_interaction::Direction::Inbound => Self::Inbound,
            crate::schema::request_interaction::Direction::Outbound => Self::Outbound,
        }
    }
}

impl From<Direction> for crate::schema::request_interaction::Direction {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::Inbound => Self::Inbound,
            Direction::Outbound => Self::Outbound,
        }
    }
}
