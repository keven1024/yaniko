use serde::{Serialize, de::DeserializeOwned};
use std::error::Error;

pub async fn execute_script<T, P>(
    script: String,
    props: P,
) -> Result<T, Box<dyn Error + Send + Sync>>
where
    T: DeserializeOwned + Send + 'static,
    P: Serialize + Send + 'static,
{
    Ok(
        tokio::task::spawn_blocking(move || -> Result<T, Box<dyn Error + Send + Sync>> {
            let (executor, mut context) =
                crate::utils::get_context().map_err(|error| error.to_string())?;
            let props = serde_json::to_string(&props)?;
            let value = futures_lite::future::block_on(crate::utils::run_script(
                &executor,
                &mut context,
                format!("{}\nhandle({});", script, props).as_ref(),
            ))
            .map_err(|error| error.to_string())?;
            if !value.is_object() {
                return Err("expected JavaScript object".into());
            }
            let json = value
                .to_json(&mut context)
                .map_err(|error| error.to_string())?
                .ok_or("cannot convert JavaScript value to JSON")?;

            Ok(serde_json::from_value::<T>(json)?)
        })
        .await??,
    )
}
