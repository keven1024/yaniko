pub mod prefix;
pub mod request_interaction;
pub mod request_log;
pub mod script;

use sea_orm::{ColumnTrait, Condition, entity::prelude::ChronoUtc};

fn unexpired(created_at: impl ColumnTrait, seconds: Option<u32>) -> Condition {
    Condition::all().add_option(
        seconds
            .map(|ttl| created_at.gt(ChronoUtc::now().timestamp_millis() - i64::from(ttl) * 1000)),
    )
}
