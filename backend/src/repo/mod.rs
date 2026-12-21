mod prefix;
mod request_interaction;
mod request_log;
mod script;

pub use prefix::PrefixRepo;
pub use request_interaction::RequestInteractionRepo;
pub use request_log::RequestLogRepo;
pub use script::ScriptRepo;

use crate::infra::{DB, DbResult};
use sea_orm::{ColumnTrait, Condition, entity::prelude::ChronoUtc};

fn unexpired(created_at: impl ColumnTrait, seconds: Option<u32>) -> Condition {
    Condition::all().add_option(
        seconds
            .map(|ttl| created_at.gt(ChronoUtc::now().timestamp_millis() - i64::from(ttl) * 1000)),
    )
}
