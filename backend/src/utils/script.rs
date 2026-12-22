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

pub enum ScriptOutput {
    Value(serde_json::Value),
    Generator(ScriptGenerator),
}
enum Generator {
    Sync(JsGenerator),
    Async(JsAsyncGenerator),
}
pub struct ScriptGenerator {
    runtime: Box<ScriptRuntime>,
    generator: Generator,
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
        mut self,
        source: &str,
        props: impl serde::Serialize,
    ) -> Result<ScriptOutput, Box<dyn Error>> {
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
        let value = match result.as_promise() {
            Some(promise) => self.resolve(promise).await?,
            None => result,
        };
        if !value.is_object() {
            return Err("expected JavaScript object".into());
        }

        let context = &mut self.context;
        if let Ok(generator) = JsGenerator::try_from_js(&value, context)
            .map(Generator::Sync)
            .or_else(|_| JsAsyncGenerator::try_from_js(&value, context).map(Generator::Async))
        {
            return Ok(ScriptOutput::Generator(ScriptGenerator {
                runtime: Box::new(self),
                generator,
            }));
        }

        Ok(ScriptOutput::Value(
            value
                .to_json(context)?
                .ok_or("cannot convert JavaScript value to JSON")?,
        ))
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
}

impl ScriptGenerator {
    pub async fn next(&mut self) -> Result<Option<serde_json::Value>, Box<dyn Error>> {
        let runtime = &mut self.runtime;
        let result = match &self.generator {
            Generator::Sync(generator) => {
                generator.next(JsValue::undefined(), &mut runtime.context)?
            }
            Generator::Async(generator) => {
                let promise = generator.next(JsValue::undefined(), &mut runtime.context)?;
                runtime.resolve(promise).await?
            }
        };
        let context = &mut runtime.context;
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
