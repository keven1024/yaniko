use crate::{
    domain::{
        request_interaction::Direction,
        request_log::{Model, Outcome, Protocol},
    },
    infra::{DB, DbResult},
    repo::RequestLogRepo,
    service::{LogEvent, LogWorker, RequestGuard},
};
use sea_orm::{ConnectionTrait, entity::prelude::Uuid};
use serde_json::{Value, json};
use tokio::time::{Duration, Instant, sleep, timeout};

fn with_payload(payload: Value) -> Model {
    Model {
        payload: Some(payload),
        ..Default::default()
    }
}

// 同批创建、重复补充 payload 和结束只需一次插入，关闭时排空交互日志。
#[tokio::test]
async fn shutdown_merges_pending_requests() -> DbResult<()> {
    let db = DB::default();
    db.init("sqlite::memory:").await?;
    db.get()?
        .execute_unprepared(
            "CREATE TRIGGER reject_update BEFORE UPDATE ON request_log
         BEGIN SELECT RAISE(ABORT, 'unexpected update'); END",
        )
        .await?;
    let (queue, worker) = LogWorker::init_channel();
    let guard = RequestGuard::new(Instant::now(), Some(queue));
    guard
        .upsert_log_event(LogEvent::Create(Model::default()))
        .await;
    let id = guard.id().unwrap();
    guard
        .upsert_log_event(LogEvent::Update(with_payload(json!(1))))
        .await;
    guard
        .upsert_log_event(LogEvent::Update(with_payload(json!(2))))
        .await;
    guard
        .upsert_log_event(LogEvent::interaction(
            Direction::Outbound,
            0,
            json!("hello"),
        ))
        .await;
    guard
        .upsert_log_event(LogEvent::interaction(
            Direction::Outbound,
            1,
            json!("world"),
        ))
        .await;
    guard
        .upsert_log_event(LogEvent::Update(Outcome::Completed.into()))
        .await;
    guard
        .upsert_log_event(LogEvent::Update(Outcome::Failed.into()))
        .await;
    drop(guard);
    timeout(Duration::from_secs(2), worker.run(&db)).await?;
    let log = RequestLogRepo::new(&db).get_by_id(id).await?.unwrap();
    assert_eq!(log.payload, Some(json!(2)));
    assert_eq!(log.outcome, Some(Outcome::Completed));
    assert!(log.duration.is_some());
    assert_eq!(log.interactions.len(), 2);
    for content in ["hello", "world"] {
        assert!(
            log.interactions
                .iter()
                .any(|row| row.payload["content"] == content)
        );
    }
    Ok(())
}

// 定时刷盘后，进行中的请求仍能补写内容和终态。
#[tokio::test]
async fn running_stream_finishes_after_timer_flush() -> DbResult<()> {
    let db = DB::default();
    db.init("sqlite::memory:").await?;
    let (queue, worker) = LogWorker::init_channel();
    let guard = RequestGuard::new(Instant::now(), Some(queue));
    guard
        .upsert_log_event(LogEvent::Create(Model::default()))
        .await;
    guard
        .upsert_log_event(LogEvent::Update(with_payload(json!("open"))))
        .await;
    let id = guard.id().unwrap();
    let logs = RequestLogRepo::new(&db);
    let started = Instant::now();
    let stream = async move {
        loop {
            if let Some(log) = logs.get_by_id(id).await? {
                assert!(started.elapsed() >= Duration::from_secs(1));
                assert_eq!(log.outcome, None);
                break;
            }
            sleep(Duration::from_millis(20)).await;
        }
        guard
            .upsert_log_event(LogEvent::Update(Model {
                status: 101,
                protocol: Protocol::WebSocket,
                ..Default::default()
            }))
            .await;
        guard
            .upsert_log_event(LogEvent::Update(with_payload(json!("closed"))))
            .await;
        guard
            .upsert_log_event(LogEvent::Update(Outcome::Aborted.into()))
            .await;
        DbResult::Ok(())
    };
    let (_, result) = timeout(Duration::from_secs(4), async {
        tokio::join!(worker.run(&db), stream)
    })
    .await?;
    result?;
    let log = logs.get_by_id(id).await?.unwrap();
    assert_eq!(log.status, 101);
    assert_eq!(log.protocol, Protocol::WebSocket);
    assert_eq!(log.payload, Some(json!("closed")));
    assert_eq!(log.outcome, Some(Outcome::Aborted));
    Ok(())
}

// 队列满时新请求等待空位，释放后继续写入，取消中的请求也能补写终态。
#[tokio::test]
async fn full_queue_waits_for_capacity() -> DbResult<()> {
    let db = DB::default();
    db.init("sqlite::memory:").await?;
    let (queue, worker) = LogWorker::init_channel();
    let guard = RequestGuard::new(Instant::now(), Some(queue.clone()));
    guard
        .upsert_log_event(LogEvent::Create(Model::default()))
        .await;
    let id = guard.id().unwrap();
    let sender = queue.clone();
    let reserved = sender.try_reserve_many(sender.capacity()).unwrap();
    let next = RequestGuard::new(Instant::now(), Some(queue));
    {
        let create = next.upsert_log_event(LogEvent::Create(Model::default()));
        tokio::pin!(create);
        assert!(futures_util::poll!(&mut create).is_pending());
        drop(guard);
        drop(reserved);
        drop(sender);
        create.await;
    }
    let next_id = next.id().unwrap();
    next.upsert_log_event(LogEvent::Update(Outcome::Completed.into()))
        .await;
    drop(next);
    timeout(Duration::from_secs(2), worker.run(&db)).await?;
    let logs = RequestLogRepo::new(&db);
    assert_eq!(
        logs.get_by_id(id).await?.unwrap().outcome,
        Some(Outcome::Failed)
    );
    assert_eq!(
        logs.get_by_id(next_id).await?.unwrap().outcome,
        Some(Outcome::Completed)
    );
    Ok(())
}

// 同批结束、补写和重复结束时，只更新允许修改的字段，忽略不存在的请求。
#[tokio::test]
async fn mixed_log_updates_preserve_existing_fields() -> DbResult<()> {
    let db = DB::default();
    db.init("sqlite::memory:").await?;
    let logs = RequestLogRepo::new(&db);
    let [open, closed, retry, missing] = std::array::from_fn(|_| Uuid::new_v4());
    logs.create_many(
        [open, closed, retry]
            .map(|id| Model {
                id,
                outcome: (id != open).then_some(Outcome::Completed),
                payload: Some(json!("original")),
                ..Default::default()
            })
            .into(),
    )
    .await?;
    logs.update_many(
        [open, closed, retry, missing]
            .map(|id| Model {
                id,
                outcome: (id != closed).then_some(Outcome::Failed),
                duration: (id != closed).then_some(12.5),
                payload: (id != open).then(|| json!("changed")),
                ..Default::default()
            })
            .into(),
    )
    .await?;

    let finished = logs.get_by_id(open).await?.unwrap();
    assert_eq!(finished.outcome, Some(Outcome::Failed));
    assert_eq!(finished.duration, Some(12.5));
    assert_eq!(finished.payload, Some(json!("original")));
    let patched = logs.get_by_id(closed).await?.unwrap();
    assert_eq!(patched.outcome, Some(Outcome::Completed));
    assert_eq!(patched.payload, Some(json!("changed")));
    let unchanged = logs.get_by_id(retry).await?.unwrap();
    assert_eq!(unchanged.outcome, Some(Outcome::Completed));
    assert_eq!(unchanged.duration, None);
    assert_eq!(unchanged.payload, Some(json!("original")));
    assert!(logs.get_by_id(missing).await?.is_none());
    Ok(())
}
