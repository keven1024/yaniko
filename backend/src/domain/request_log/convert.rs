use super::entity::{Model, Protocol};

impl From<crate::schema::request_log::Model> for Model {
    fn from(model: crate::schema::request_log::Model) -> Self {
        Self {
            id: model.id,
            session_id: model.session_id,
            method: model.method,
            protocol: model.protocol.into(),
            status: model.status,
            path: model.path,
            ip: model.ip,
            payload: model.payload,
            interactions: Vec::new(),
            created_at: model.created_at,
        }
    }
}

impl From<crate::schema::request_log::Protocol> for Protocol {
    fn from(protocol: crate::schema::request_log::Protocol) -> Self {
        match protocol {
            crate::schema::request_log::Protocol::Http => Self::Http,
            crate::schema::request_log::Protocol::Sse => Self::Sse,
            crate::schema::request_log::Protocol::WebSocket => Self::WebSocket,
            crate::schema::request_log::Protocol::Grpc => Self::Grpc,
        }
    }
}

impl From<Protocol> for crate::schema::request_log::Protocol {
    fn from(protocol: Protocol) -> Self {
        match protocol {
            Protocol::Http => Self::Http,
            Protocol::Sse => Self::Sse,
            Protocol::WebSocket => Self::WebSocket,
            Protocol::Grpc => Self::Grpc,
        }
    }
}
