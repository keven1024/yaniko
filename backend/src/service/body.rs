use async_stream::stream;
use futures_core::Stream;
use rand::prelude::IndexedRandom;
use serde_json::Value;
use std::pin::Pin;
use std::time::Duration;
use tokio::time::sleep;

pub type BodyStream<T = Value> = Pin<Box<dyn Stream<Item = Result<T, std::io::Error>> + Send>>;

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
