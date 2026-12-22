use boa_engine::JsString;
use boa_engine::value::TryFromJs;
use boa_engine::vm::RuntimeLimits;
use boa_engine::{
    JsArgs, JsValue, Module, NativeFunction, Source,
    builtins::promise::PromiseState,
    context::{Context, ContextBuilder},
    job::{JobExecutor, SimpleJobExecutor},
    module::IdleModuleLoader,
    object::builtins::{JsAsyncGenerator, JsGenerator, JsPromise},
};
use std::error::Error;
use std::time::Duration;
use std::{cell::RefCell, rc::Rc};

pub struct ScriptRuntime {
    executor: Rc<SimpleJobExecutor>,
    context: Context,
}

impl ScriptRuntime {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let executor = Rc::new(SimpleJobExecutor::new());

        let mut limits = RuntimeLimits::default();

        limits.set_loop_iteration_limit(100_000);
        limits.set_recursion_limit(256);
        limits.set_stack_size_limit(10_240);
        limits.set_backtrace_limit(32);

        let mut context = ContextBuilder::new()
            // 禁止 JavaScript 脚本导入外部模块
            .module_loader(Rc::new(IdleModuleLoader))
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
        Ok(Self { executor, context })
    }

    pub async fn run(
        &mut self,
        source: &str,
        props: impl serde::Serialize,
    ) -> Result<JsValue, Box<dyn Error>> {
        let context = &mut self.context;
        let module = Module::parse(Source::from_bytes(source), None, context)?;
        let promise = module.load_link_evaluate(context);
        self.resolve(promise).await?;

        let context = &mut self.context;
        let entry = module
            .get_value(JsString::from("default"), context)?
            .as_callable()
            .ok_or("expected a default function export")?;
        let props = JsValue::from_json(&serde_json::to_value(props)?, context)?;
        let result = entry.call(&JsValue::undefined(), &[props], context)?;
        match result.as_promise() {
            Some(promise) => self.resolve(promise).await,
            None => Ok(result),
        }
    }

    async fn resolve(&mut self, promise: JsPromise) -> Result<JsValue, Box<dyn Error>> {
        self.executor
            .clone()
            .run_jobs_async(&RefCell::new(&mut self.context))
            .await?;
        match promise.state() {
            PromiseState::Fulfilled(value) => Ok(value),
            PromiseState::Rejected(err) => {
                Err(err.to_string(&mut self.context)?.to_std_string()?.into())
            }
            PromiseState::Pending => Err("script promise is still pending".into()),
        }
    }

    pub fn to_json(&mut self, value: &JsValue) -> boa_engine::JsResult<Option<serde_json::Value>> {
        value.to_json(&mut self.context)
    }

    pub fn generator(&mut self, value: &JsValue) -> Option<ScriptGenerator> {
        JsGenerator::try_from_js(value, &mut self.context)
            .map(ScriptGenerator::Sync)
            .or_else(|_| {
                JsAsyncGenerator::try_from_js(value, &mut self.context).map(ScriptGenerator::Async)
            })
            .ok()
    }

    pub async fn next(
        &mut self,
        generator: &ScriptGenerator,
    ) -> Result<Option<serde_json::Value>, Box<dyn Error>> {
        let result = match generator {
            ScriptGenerator::Sync(generator) => {
                generator.next(JsValue::undefined(), &mut self.context)?
            }
            ScriptGenerator::Async(generator) => {
                let promise = generator.next(JsValue::undefined(), &mut self.context)?;
                self.resolve(promise).await?
            }
        };
        let context = &mut self.context;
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

pub enum ScriptGenerator {
    Sync(JsGenerator),
    Async(JsAsyncGenerator),
}
