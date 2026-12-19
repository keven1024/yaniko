use crate::utils::{ScriptGenerator, get_context, run_script};
use serde_json::json;

#[tokio::test]
async fn runs_async_generator_and_collects_yields() {
    let (executor, mut context) = get_context().unwrap();
    let value = run_script(
        &executor,
        &mut context,
        "async function* count() { yield 1; yield await Promise.resolve(2); yield 3; } count()",
    )
    .await
    .unwrap();
    let generator = ScriptGenerator::from_value(&value, &mut context).unwrap();
    let mut yielded = Vec::new();
    while let Some(value) = generator.next(&executor, &mut context).await.unwrap() {
        yielded.push(value);
    }
    assert_eq!(json!(yielded), json!([1, 2, 3]));
}
