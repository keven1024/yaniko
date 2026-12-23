use sea_orm::entity::prelude::{ChronoUtc, Uuid};

// insert_many 不执行单条插入的 before_save，缺省值在这里补齐。
pub fn uuid_or_new(id: Uuid) -> Uuid {
    if id.is_nil() { Uuid::new_v4() } else { id }
}

pub fn timestamp_or_now(created_at: i64) -> i64 {
    if created_at == 0 {
        ChronoUtc::now().timestamp_millis()
    } else {
        created_at
    }
}
