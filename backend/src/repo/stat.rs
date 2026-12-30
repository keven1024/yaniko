use crate::{
    config::get_config,
    infra::{DB, DbResult},
    schema::{prefix, request_log, script},
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, FromQueryResult,
    sea_query::{Expr, Query, SelectStatement},
};
use serde::Serialize;

#[derive(FromQueryResult, Serialize)]
pub struct BasicStat {
    script: i64,
    log: i64,
    avg_duration: Option<f64>,
    max_duration: Option<f64>,
    prefix: i64,
}

fn count_condition(created_at: impl ColumnTrait, expiration: Option<u32>) -> SelectStatement {
    Query::select()
        .expr(Expr::cust("COUNT(*)"))
        .from(created_at.entity_name())
        .cond_where(super::unexpired(created_at, expiration))
        .to_owned()
}

pub struct StatRepo<'a> {
    conn: &'a DB,
}

impl<'a> StatRepo<'a> {
    pub fn new(conn: &'a DB) -> Self {
        Self { conn }
    }

    pub async fn basic(&self) -> DbResult<BasicStat> {
        let config = get_config();
        let row = self
            .conn
            .get()?
            .query_one(
                Query::select()
                    .expr_as(
                        count_condition(script::Column::CreatedAt, config.script.expiration),
                        "script",
                    )
                    .from(request_log::Entity)
                    .cond_where(super::unexpired(
                        request_log::Column::CreatedAt,
                        config.log.expiration,
                    ))
                    .expr_as(Expr::cust("COUNT(*)"), "log")
                    .expr_as(
                        Expr::cust("AVG(duration) FILTER (WHERE protocol = 'http')"),
                        "avg_duration",
                    )
                    .expr_as(
                        Expr::cust("MAX(duration) FILTER (WHERE protocol = 'http')"),
                        "max_duration",
                    )
                    .expr_as(
                        count_condition(prefix::Column::CreatedAt, config.prefix.expiration),
                        "prefix",
                    ),
            )
            .await?
            .ok_or("missing statistics")?;
        Ok(BasicStat::from_query_result(&row, "")?)
    }
}
