use boa_engine::JsString;
use boa_engine::value::TryFromJs;
use boa_engine::vm::RuntimeLimits;
use boa_engine::{
    JsArgs, JsValue, NativeFunction, Script, Source,
    builtins::promise::PromiseState,
    context::{Context, ContextBuilder},
    job::{JobExecutor, SimpleJobExecutor},
    object::builtins::{JsAsyncGenerator, JsGenerator},
};
use std::error::Error;
use std::time::Duration;
use std::{cell::RefCell, rc::Rc};

pub fn get_context() -> Result<(Rc<SimpleJobExecutor>, Context), Box<dyn Error>> {
    let executor = Rc::new(SimpleJobExecutor::new());

    let mut limits = RuntimeLimits::default();

    limits.set_loop_iteration_limit(100_000);
    limits.set_recursion_limit(256);
    limits.set_stack_size_limit(10_240);
    limits.set_backtrace_limit(32);

    let mut context = ContextBuilder::new()
        .job_executor(executor.clone())
        .build()?;
    context.set_runtime_limits(limits);
    context.register_global_builtin_callable(
        JsString::from("sleep"),
        1,
        NativeFunction::from_async_fn(async |_, args, context| {
            let ms = args
                .get_or_undefined(0)
                .to_index(&mut context.borrow_mut())?;
            tokio::time::sleep(Duration::from_millis(ms)).await;
            Ok(JsValue::undefined())
        }),
    )?;
    Ok((executor, context))
}

pub async fn run_script(
    executor: &Rc<SimpleJobExecutor>,
    context: &mut Context,
    value: &str,
) -> Result<JsValue, Box<dyn Error>> {
    let script = Script::parse(Source::from_bytes(value), None, context)?;
    let result = script.evaluate_async(context).await?;

    executor
        .clone()
        .run_jobs_async(&RefCell::new(context))
        .await?;

    Ok(result)
}

pub enum ScriptGenerator {
    Sync(JsGenerator),
    Async(JsAsyncGenerator),
}

impl ScriptGenerator {
    pub fn from_value(value: &JsValue, context: &mut Context) -> Option<Self> {
        JsGenerator::try_from_js(value, context)
            .map(Self::Sync)
            .or_else(|_| JsAsyncGenerator::try_from_js(value, context).map(Self::Async))
            .ok()
    }

    pub async fn next(
        &self,
        executor: &Rc<SimpleJobExecutor>,
        context: &mut Context,
    ) -> Result<Option<serde_json::Value>, Box<dyn Error>> {
        let result = match self {
            Self::Sync(generator) => generator.next(JsValue::undefined(), context)?,
            Self::Async(generator) => {
                let promise = generator.next(JsValue::undefined(), context)?;
                executor
                    .clone()
                    .run_jobs_async(&RefCell::new(context))
                    .await?;
                match promise.state() {
                    PromiseState::Fulfilled(value) => value,
                    PromiseState::Rejected(err) => {
                        return Err(err.to_string(context)?.to_std_string()?.into());
                    }
                    PromiseState::Pending => {
                        return Err("generator promise is still pending".into());
                    }
                }
            }
        };
        let result = result.as_object().ok_or("invalid generator result")?;
        if result.get(JsString::from("done"), context)?.to_boolean() {
            return Ok(None);
        }
        result
            .get(JsString::from("value"), context)?
            .to_json(context)?
            .map(Some)
            .ok_or_else(|| "yield must contain a JSON value".into())
    }
}
