use crate::{infra::get_db, repo::ScriptRepo, utils::CommandError};

pub async fn parse_script_cmd(args: &[String]) -> Result<String, CommandError> {
    let id = args.first().ok_or("missing script id")?;
    Ok(ScriptRepo::new(get_db())
        .get_by_id(id)
        .await?
        .ok_or("script not found")?
        .source)
}
