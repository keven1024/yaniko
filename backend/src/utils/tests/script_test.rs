use boa_engine::value::TryFromJs;
use std::{cell::RefCell, rc::Rc};

use crate::utils::{get_context, run_script, run_yield_script};

#[tokio::test]
async fn runs_async_generator_and_collects_yields() {
    let (executor, mut context) = get_context().unwrap();
    let generator = run_script(
        &executor,
        &mut context,
        "async function* count() { yield 1; yield 2; yield 3; } count()",
    )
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
        .map(|value| i32::try_from_js(value, &mut context).unwrap())
        .collect();

    assert_eq!(values, vec![1, 2, 3]);
}
