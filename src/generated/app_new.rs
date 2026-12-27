// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::helpers::yaml;
use crate::task_common::error::TaskError;
use gallium_api_client::apis::applications_api;

#[derive(clap::Args)]
#[command(group(FileArg::required_with(["image"])))]
#[command(mut_arg(
    FileArg::FROM_FILE,
    FileArg::help("AppSpec that describes the new app")
))]
#[command(mut_arg(
    FileArg::FROM_STDIN,
    FileArg::help("Read the AppSpec that describes the new app from standard input")
))]
pub struct Args {
    /// Name of the new app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Identifier of the container engine where the app should be created
    #[arg(long, value_name = "SLUG")]
    engine: String,
    /// Container image to deploy into the new app
    #[arg(long)]
    image: Option<String>,
    #[command(flatten)]
    source: FileArg,
    #[command(flatten)]
    output: OutputArgs,
}

pub async fn run(global_args: &GlobalArguments, args: Args) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let body = if let Some(body) = args.source.read_text().await? {
        body
    } else if let Some(image) = &args.image {
        yaml::document(yaml::map([
            ("version", yaml::string("v1")),
            (
                "containers",
                yaml::map([("app", yaml::map([("image", yaml::string(image))]))]),
            ),
        ]))?
    } else {
        return Err(TaskError::RequiredParameterMissing {
            reason: "--image, --from-file or --from-stdin",
        });
    };
    let response = applications_api::create_application(
        api_client.config(),
        crate::api::path_param(&args.engine)?,
        crate::api::path_param(&args.name)?,
        &body,
        None,
    )
    .await?;
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("Created app {} on engine {}.", args.name, args.engine),
        &args.output,
    )
}
