use super::{LogEvent, RequestGuard};
use crate::{
    domain::{request_interaction::Direction, request_log::Outcome},
    utils::{self, ScriptRuntime},
};
use async_stream::{stream, try_stream};
use axum::{
    body::Body,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use boa_engine::{JsObject, JsString, JsValue};
use futures_core::Stream;
use futures_lite::StreamExt;
use rand::prelude::IndexedRandom;
use serde_json::Value;
use std::error::Error as _;
use std::io::{Error, ErrorKind};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::{Instant, sleep, sleep_until};

pub type BodyStream<T> = Pin<Box<dyn Stream<Item = Result<T, std::io::Error>> + Send>>;

pub fn to_body_stream<T: Send + 'static>(body: Vec<T>, delay: Vec<Duration>) -> BodyStream<T> {
    let is_rand = body.len() != delay.len();
    Box::pin(stream! {
        let wait = async |index| {
            let &duration = match is_rand {
                true => delay.choose(&mut rand::rng()),
                false => delay.get(index),
            }.unwrap_or(&Duration::ZERO);
            if !duration.is_zero() {
                sleep(duration).await;
            }
        };
        wait(0).await;
        for (index, chunk) in body.into_iter().enumerate() {
            if index > 0 {
                wait(index).await;
            }
            yield Ok(chunk);
        }
    })
}

fn encode_chunks<T>(
    body: BodyStream<Value>,
    guard: Arc<RequestGuard>,
    deadline: Option<Instant>,
    mut on_compress: impl FnMut(&Value) -> Result<T, axum::Error>,
    on_finish: impl FnOnce() -> Result<Option<T>, axum::Error>,
) -> impl Stream<Item = Result<T, axum::Error>> {
    try_stream! {
        let mut body = body.enumerate();
        let timer = deadline.map(sleep_until);
        tokio::pin!(timer);
        loop {
            let next = match timer.as_mut().as_pin_mut() {
                Some(timer) => tokio::select! {
                    biased;
                    _ = timer => Err(axum::Error::new(Error::from(ErrorKind::ConnectionAborted))),
                    chunk = body.next(), if timer.deadline() > Instant::now() => Ok(chunk),
                }?,
                None => body.next().await,
            };
            let Some((index, chunk)) = next else { break };

            if chunk.is_err() {
                guard.upsert_log_event(LogEvent::Update(Outcome::Failed.into())).await;
            }
            let chunk = chunk.map_err(axum::Error::new)?;
            let encoded = on_compress(&chunk)?;
            guard.upsert_log_event(LogEvent::interaction(Direction::Outbound, index, chunk)).await;
            yield encoded;
        }
        if let Some(tail) = on_finish()? {
            yield tail;
        }
        guard.upsert_log_event(LogEvent::Update(Outcome::Completed.into())).await;
    }
}

pub fn stream_response(
    body: BodyStream<Value>,
    guard: Arc<RequestGuard>,
    encoding: &str,
    deadline: Option<Instant>,
) -> std::io::Result<Body> {
    let encoder = utils::Encoder::new(encoding)?;
    let encoder = Arc::new(Mutex::new(Some(encoder)));
    let body_stream = encode_chunks(
        body,
        guard,
        deadline,
        {
            let encoder = encoder.clone();
            move |chunk| {
                encoder
                    .lock()
                    .unwrap()
                    .as_mut()
                    .unwrap()
                    .chunk(chunk)
                    .map_err(axum::Error::new)
            }
        },
        move || {
            let encoder = encoder.lock().unwrap().take().unwrap();
            let tail = encoder.finish().map_err(axum::Error::new)?;
            Ok((!tail.is_empty()).then_some(tail))
        },
    );
    Ok(Body::from_stream(body_stream))
}

fn sse_event(chunk: &Value) -> Result<Event, axum::Error> {
    // 只识别 { event, data }，避免丢弃业务对象中的其他字段。
    let (event, data) = match (chunk, chunk.get("event"), chunk.get("data")) {
        (Value::Object(fields), Some(Value::String(name)), Some(data))
            if fields.len() == 2 && !name.contains(['\r', '\n']) =>
        {
            (Event::default().event(name), data)
        }
        _ => (Event::default(), chunk),
    };
    match data {
        Value::String(text) => Ok(event.data(text)),
        _ => event.json_data(data),
    }
}

pub fn sse_response(
    body: BodyStream<Value>,
    guard: Arc<RequestGuard>,
    deadline: Option<Instant>,
    keep_alive: Duration,
) -> axum::response::Response {
    let stream =
        encode_chunks(body, guard, deadline, sse_event, || Ok(None)).map(|event| match event {
            Ok(event) => Ok(event),
            Err(error)
                if error
                    .source()
                    .and_then(|source| source.downcast_ref::<Error>())
                    .is_some_and(|e| e.kind() == ErrorKind::ConnectionAborted) =>
            {
                Err(error)
            }
            Err(error) => Ok(Event::default().event("error").data(error.to_string())),
        });
    let sse = Sse::new(stream);
    if keep_alive.is_zero() {
        return sse.into_response();
    }
    sse.keep_alive(KeepAlive::new().interval(keep_alive).text("keep-alive"))
        .into_response()
}

pub async fn resolve_body(
    runtime: &mut ScriptRuntime,
    object: JsObject,
) -> Result<JsValue, Box<dyn std::error::Error>> {
    let body = object.get(JsString::from("body"), &mut runtime.context)?;
    let body = match body.as_callable() {
        Some(function) => function.call(&object.into(), &[], &mut runtime.context)?,
        None => body,
    };
    runtime.resolve(body).await
}
