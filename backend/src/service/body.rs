use async_stream::stream;
use futures_core::Stream;
use rand::prelude::IndexedRandom;
use serde_json::Value;
use std::pin::Pin;
use std::time::Duration;
use tokio::time::sleep;

pub type BodyStream = Pin<Box<dyn Stream<Item = Result<Value, std::io::Error>> + Send>>;

pub fn to_body_stream(
    body: Vec<Value>,
    delay: Vec<f64>,
    // stream: Option<&str>,
    // data: &Value,
) -> BodyStream {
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
        if !is_rand {
            let selected = body.choose(&mut rand::rng()).cloned();
            if let Some(raw) = selected {
                yield Ok(raw);
            }
        } else {
            for (index, chunk) in body.into_iter().enumerate() {
                if index > 0 {
                    wait(index).await;
                }
                yield Ok(chunk);
            }
        }
    })
}
