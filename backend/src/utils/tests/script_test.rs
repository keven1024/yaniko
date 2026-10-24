use std::cell::RefCell;

use boa_engine::{Script, Source, job::JobExecutor};

use crate::utils::{get_context, run_yield_script};

#[tokio::test]
async fn runs_async_generator_and_collects_yields() {
    let (executor, mut context) = get_context().unwrap();
    let script = Script::parse(
        Source::from_bytes("async function* count() { yield 1; yield 2; yield 3; } count()"),
        None,
        &mut context,
    )
    .unwrap();
    let generator = script.evaluate_async(&mut context).await.unwrap();
    executor
        .clone()
        .run_jobs_async(&RefCell::new(&mut context))
        .await
        .unwrap();

    let mut yielded = Vec::new();

    run_yield_script(&executor, &mut context, generator, |value| {
        yielded.push(value);
        async { Ok(()) }
    })
    .await
    .unwrap();

    let values: Vec<i32> = yielded
        .iter()
        .map(|value| value.parse::<i32>().unwrap())
        .collect();

    assert_eq!(values, vec![1, 2, 3]);
}
