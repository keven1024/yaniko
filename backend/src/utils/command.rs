use crate::utils;
use std::{error::Error, future::Future, time::Duration};

pub type CommandError = Box<dyn Error + Send + Sync>;

pub fn split_commands(path: &str) -> Result<Vec<(String, Vec<String>)>, CommandError> {
    utils::split_unescaped(path, '/')
        .map(|chunk| {
            let mut parts = utils::split_unescaped(chunk, ':');
            let cmd = parts.next().ok_or("failed to get command value")?;
            let args = parts.map(utils::clean_unescape).collect::<Result<_, _>>()?;
            Ok((cmd.to_owned(), args))
        })
        .collect()
}

pub async fn parse_command<T, F, Fut>(path: &str, callback: F) -> Result<T, CommandError>
where
    T: Default,
    F: Fn(T, String, Vec<String>) -> Fut,
    Fut: Future<Output = Result<T, CommandError>> + Send,
{
    let mut result: T = T::default();

    for (cmd, args) in split_commands(path)? {
        result = callback(result, cmd, args).await?
    }
    Ok(result)
}

pub fn parse_body_cmd(args: Vec<String>) -> Result<Vec<String>, CommandError> {
    if args.is_empty() {
        return Err("missing body value".into());
    }
    Ok(args)
}

pub fn parse_duration_cmd(args: Vec<String>) -> Result<Vec<Duration>, CommandError> {
    if args.is_empty() {
        return Err("missing delay value".into());
    }
    args.into_iter()
        .map(|value| {
            let seconds = value.parse::<f64>()?;
            if !(0.0..=120.0).contains(&seconds) {
                return Err("duration must be between 0 and 120 seconds".into());
            }
            Ok(Duration::try_from_secs_f64(seconds)?)
        })
        .collect()
}

pub fn parse_timeout_cmd(name: &str, args: Vec<String>) -> Result<Duration, CommandError> {
    match args.len() {
        0 => Ok(Duration::ZERO),
        1 => Ok(parse_duration_cmd(args)?[0]),
        _ => Err(format!("{name} accepts at most one duration").into()),
    }
}
