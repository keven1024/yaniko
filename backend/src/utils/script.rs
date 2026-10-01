use boa_engine::value::TryFromJs;
use boa_engine::vm::RuntimeLimits;
use boa_engine::JsString;
use boa_engine::{
    builtins::promise::PromiseState,
    context::{Context, ContextBuilder},
    job::{JobExecutor, SimpleJobExecutor},
    object::builtins::JsAsyncGenerator,
    JsResult, JsValue, Script, Source,
};
use std::{cell::RefCell, rc::Rc};

pub fn get_context() -> Result<(Rc<SimpleJobExecutor>, Context), String> {
    let executor = Rc::new(SimpleJobExecutor::new());

    let mut limits = RuntimeLimits::default();

    limits.set_loop_iteration_limit(100_000);
    limits.set_recursion_limit(256);
    limits.set_stack_size_limit(10_240);
    limits.set_backtrace_limit(32);

    let mut context = ContextBuilder::new()
        .job_executor(executor.clone())
        .build()
        .map_err(|e| e.to_string())?;
    context.set_runtime_limits(limits);
    return Ok((executor, context));
}

pub async fn run_script(
    executor: Rc<SimpleJobExecutor>,
    mut context: Context,
    value: &str,
) -> JsResult<JsValue> {
    let script = Script::parse(Source::from_bytes(value), None, &mut context)?;
    let result = script.evaluate_async(&mut context).await?;

    executor.run_jobs_async(&RefCell::new(&mut context)).await?;

    Ok(result)
}

pub async fn run_yield_script<F, Fut>(
    executor: Rc<SimpleJobExecutor>,
    mut context: Context,
    value: JsValue,
    mut on_send: F,
) -> Result<(), String>
where
    F: FnMut(JsValue) -> Fut,
    Fut: Future<Output = Result<(), String>>,
{
    let generator =
        JsAsyncGenerator::try_from_js(&value, &mut context).map_err(|e| e.to_string())?;

    loop {
        let promise = generator
            .next(JsValue::undefined(), &mut context)
            .map_err(|e| e.to_string())?;
        executor
            .clone()
            .run_jobs_async(&RefCell::new(&mut context))
            .await
            .map_err(|e| e.to_string())?;

        if let PromiseState::Fulfilled(result) = promise.state() {
            let result_obj = result
                .as_object()
                .ok_or_else(|| "next() result is not an object".to_string())?;

            let done = result_obj
                .get(JsString::from("done"), &mut context)
                .map_err(|e| e.to_string())?
                .to_boolean();

            if done {
                // 生成器结束
                return Ok(());
            }
            let value = result_obj
                .get(JsString::from("value"), &mut context)
                .map_err(|e| e.to_string())?;
            on_send(value).await?;
        }
    }
}
