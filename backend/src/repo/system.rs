use std::collections::BTreeMap;

use crate::{
    config::get_config,
    infra::{DB, DbResult},
    schema::{prefix, request_log, script},
};
use sea_orm::{
    ColumnTrait, ConnectionTrait, EntityTrait, ExprTrait, FromQueryResult, QueryFilter,
    QuerySelect,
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

#[derive(FromQueryResult)]
struct Bucket {
    bucket: i64,
    protocol: String,
    outcome: Option<String>,
    total: i64,
}

#[derive(Serialize)]
struct Counts {
    protocol: BTreeMap<String, i64>,
    outcome: BTreeMap<String, i64>,
}

impl Default for Counts {
    fn default() -> Self {
        Self {
            protocol: ["http", "sse", "websocket", "grpc"]
                .map(|key| (key.into(), 0))
                .into(),
            outcome: ["completed", "aborted", "failed", "unknown"]
                .map(|key| (key.into(), 0))
                .into(),
        }
    }
}

#[derive(Serialize)]
pub struct ChartPoint {
    hour: i64,
    #[serde(flatten)]
    counts: Counts,
}

fn count_condition(created_at: impl ColumnTrait, expiration: Option<u32>) -> SelectStatement {
    Query::select()
        .expr(Expr::cust("COUNT(*)"))
        .from(created_at.entity_name())
        .cond_where(super::unexpired(created_at, expiration))
        .to_owned()
}

pub struct SystemRepo<'a> {
    conn: &'a DB,
}

impl<'a> SystemRepo<'a> {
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

    pub async fn chart(&self, start: i64, end: i64) -> DbResult<Vec<ChartPoint>> {
        use request_log::Column::{CreatedAt, Outcome, Protocol};

        // 目标 30 个点，间隔四舍五入到整分钟，最短一分钟。
        let span = end - start;
        let interval = std::cmp::max(1, (span as f64 / 30.0 / 60_000.0).round() as i64) * 60_000;
        let rows = request_log::Entity::find()
            .filter(CreatedAt.gte(start))
            .filter(CreatedAt.lt(end))
            .filter(super::unexpired(CreatedAt, get_config().log.expiration))
            .select_only()
            .column_as(Expr::col(CreatedAt).sub(start).div(interval), "bucket")
            .columns([Protocol, Outcome])
            .column_as(Expr::cust("COUNT(*)"), "total")
            .group_by(Expr::col("bucket"))
            .group_by(Protocol)
            .group_by(Outcome)
            .into_model::<Bucket>()
            .all(&self.conn.get()?)
            .await?;

        if rows.is_empty() {
            return Ok(vec![]);
        }
        let mut points: Vec<_> = (start..end)
            .step_by(interval as usize)
            .map(|hour| ChartPoint {
                hour,
                counts: Counts::default(),
            })
            .collect();
        for row in rows {
            let counts = &mut points[row.bucket as usize].counts;
            *counts.protocol.entry(row.protocol).or_default() += row.total;
            *counts
                .outcome
                .entry(row.outcome.unwrap_or_else(|| "unknown".into()))
                .or_default() += row.total;
        }
        Ok(points)
    }
}
