use crate::args::GlobalArguments;
use crate::helpers::engine::app_engine;
use crate::helpers::output::OutputArgs;
use crate::task_common::error::{AppNotDeployedSnafu, TaskError};
use gallium_api_client::apis::applications_api;
use snafu::OptionExt;

#[derive(clap::Args)]
pub(crate) struct GetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    /// Print the currently-deployed AppSpec
    #[arg(long)]
    running: bool,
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
    let engine = crate::api::path_param(&engine)?;
    let name = crate::api::path_param(&args.name)?;
    let document = if args.running {
        let app = applications_api::get_application(api_client.config(), engine, name).await?;
        let lockfile = app
            .status
            .running_lockfile
            .context(AppNotDeployedSnafu { name })?;
        applications_api::get_lockfile_spec(
            api_client.config(),
            engine,
            name,
            crate::api::path_param(&lockfile.id)?,
        )
        .await?
    } else {
        applications_api::get_application_spec(api_client.config(), engine, name).await?
    };
    print!("{document}");
    Ok(())
}
