use super::{RequestGuard, log::log_response_chunk};
use crate::{domain::request_log::Outcome, utils};
use async_stream::{stream, try_stream};
use axum::{
    body::Body,
    response::{
        IntoResponse,
        sse::{Event, KeepAlive, Sse},
    },
};
use futures_core::Stream;
use futures_lite::StreamExt;
use rand::prelude::IndexedRandom;
use serde_json::Value;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::time::sleep;

pub type BodyStream<T> = Pin<Box<dyn Stream<Item = Result<T, std::io::Error>> + Send>>;

pub fn to_body_stream<T: Send + 'static>(body: Vec<T>, delay: Vec<f64>) -> BodyStream<T> {
    let is_rand = body.len() != delay.len();
    Box::pin(stream! {
        let wait = async |index| {
            let &seconds = match is_rand {
                true => delay.choose(&mut rand::rng()),
                false => delay.get(index),
            }.unwrap_or(&0.0);
            if seconds > 0.0 {
                sleep(Duration::from_secs_f64(seconds)).await;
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
    mut on_compress: impl FnMut(&Value) -> Result<T, axum::Error>,
    on_finish: impl FnOnce() -> Result<Option<T>, axum::Error>,
) -> impl Stream<Item = Result<T, axum::Error>> {
    try_stream! {
        let mut body = body.enumerate();
        while let Some((index, chunk)) = body.next().await {
            if chunk.is_err() {
                guard.finish(Outcome::Failed).await;
            }
            let chunk = chunk.map_err(axum::Error::new)?;
            let encoded = on_compress(&chunk)?;
            log_response_chunk(guard.id.get().copied(), index, chunk).await;
            yield encoded;
        }
        if let Some(tail) = on_finish()? {
            yield tail;
        }
        guard.finish(Outcome::Completed).await;
    }
}

pub fn stream_response(
    body: BodyStream<Value>,
    guard: Arc<RequestGuard>,
    encoding: &str,
) -> std::io::Result<Body> {
    let encoder = utils::Encoder::new(encoding)?;
    let encoder = Arc::new(Mutex::new(Some(encoder)));
    let body_stream = encode_chunks(
        body,
        guard,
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

pub fn sse_response(body: BodyStream<Value>, guard: Arc<RequestGuard>) -> impl IntoResponse {
    let stream = encode_chunks(
        body,
        guard,
        |chunk| match chunk {
            Value::String(text) => Ok(Event::default().data(text)),
            _ => Event::default().json_data(chunk),
        },
        || Ok(None),
    )
    .map(|event| {
        Ok::<_, std::convert::Infallible>(
            event.unwrap_or_else(|error| Event::default().event("error").data(error.to_string())),
        )
    });
    Sse::new(stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(15))
            .text("keep-alive"),
    )
}
