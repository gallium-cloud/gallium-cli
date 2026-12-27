// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::engine::app_engine;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::task_common::error::TaskError;
use gallium_api_client::apis::applications_api;

#[derive(clap::Args)]
#[command(group(FileArg::required_with([])))]
#[command(mut_arg(FileArg::FROM_FILE, FileArg::help("Updated AppSpec to apply")))]
#[command(mut_arg(
    FileArg::FROM_STDIN,
    FileArg::help("Read the updated AppSpec to apply from standard input")
))]
pub struct Args {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    source: FileArg,
    #[command(flatten)]
    output: OutputArgs,
}

pub async fn run(global_args: &GlobalArguments, args: Args) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let Some(body) = args.source.read_text().await? else {
        return Err(TaskError::RequiredParameterMissing {
            reason: "--from-file or --from-stdin",
        });
    };
    let response = applications_api::put_application_spec(
        api_client.config(),
        crate::api::path_param(&engine)?,
        crate::api::path_param(&args.name)?,
        &body,
        None,
    )
    .await?;
    let Some(response) = response else {
        return render_result(
            &serde_json::Value::Null,
            &format!(
                "{}/{}: provided AppSpec already matches current - no changes made",
                engine, args.name
            ),
            &args.output,
        );
    };
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("{}/{}: AppSpec updated.", engine, args.name),
        &args.output,
    )
}
