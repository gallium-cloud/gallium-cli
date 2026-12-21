use crate::args::GlobalArguments;
use crate::helpers::engine::app_engine;
use crate::helpers::output::OutputArgs;
use crate::task_common::error::TaskError;
use gallium_api_client::apis::applications_api;

#[derive(clap::Args)]
pub(crate) struct GetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
}

pub(crate) async fn get(
    global_args: &GlobalArguments,
    args: GetArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &OutputArgs::text(),
    )
    .await?;
    let document = applications_api::get_application_spec(
        api_client.config(),
        crate::api::path_param(&engine)?,
        crate::api::path_param(&args.name)?,
    )
    .await?;
    print!("{document}");
    Ok(())
}
