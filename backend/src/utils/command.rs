use crate::utils;
use std::{error::Error, future::Future};

pub type CommandError = Box<dyn Error + Send + Sync>;

pub async fn parse_command<T, F, Fut>(path: &str, callback: F) -> Result<T, CommandError>
where
    T: Default,
    F: Fn(T, String, Vec<String>) -> Fut,
    Fut: Future<Output = Result<T, CommandError>> + Send,
{
    let mut result: T = T::default();

    for chunk in utils::split_unescaped(path, '/') {
        let mut parts = utils::split_unescaped(chunk, ':');
        let cmd = parts.next().ok_or("failed to get command value")?; // split always returns at least one element
        let args: Vec<String> = parts.map(utils::clean_unescape).collect::<Result<_, _>>()?;
        result = callback(result, cmd.to_owned(), args).await?
    }
    Ok(result)
}

pub fn parse_body_cmd(args: Vec<String>) -> Result<Vec<String>, CommandError> {
    if args.is_empty() {
        return Err("missing body value".into());
    }
    Ok(args)
}

pub fn parse_delay_cmd(args: Vec<String>) -> Result<Vec<f64>, CommandError> {
    if args.is_empty() {
        return Err("missing delay value".into());
    }
    Ok(args
        .into_iter()
        .map(|value| -> Result<f64, CommandError> {
            let mut delay = value.parse::<f64>()?;

            if !delay.is_finite() || delay < 0.0 {
                return Err("delay must be a non-negative finite number".into());
            }
            delay = (delay * 10.0).round() / 10.0;

            Ok(delay)
        })
        .collect::<Result<Vec<f64>, CommandError>>()?)
}
