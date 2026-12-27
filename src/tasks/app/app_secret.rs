use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::encrypt::encrypt_for_engine;
use crate::helpers::engine::app_engine;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::helpers::secret_input::read_secret;
use crate::task_common::error::{SecretNotDeclaredSnafu, TaskError};
use gallium_api_client::apis::{applications_api, configuration_api};
use gallium_api_client::models::{ConfiguredInput, InputType};
use snafu::OptionExt;

#[derive(clap::Args)]
#[command(mut_arg(
    FileArg::FROM_FILE,
    FileArg::help("File that holds the value of the secret")
))]
#[command(mut_arg(
    FileArg::FROM_STDIN,
    FileArg::help("Read the value of the secret from standard input")
))]
pub(crate) struct SetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Key of the secret input in the AppSpec
    key: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    source: FileArg,
    #[command(flatten)]
    output: OutputArgs,
}

pub(crate) async fn set(
    global_args: &GlobalArguments,
    args: SetArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let engine_param = crate::api::path_param(&engine)?;
    let app_name = crate::api::path_param(&args.name)?;
    let secret_key = crate::api::path_param(&args.key)?;

    let app =
        applications_api::get_application(api_client.config(), engine_param, app_name).await?;
    let _input: &ConfiguredInput = app
        .configuration
        .inputs
        .get(secret_key)
        .filter(|input| input.r#type == InputType::Secret)
        .context(SecretNotDeclaredSnafu {
            name: app_name,
            key: secret_key,
        })?;

    let question = format!("Value of secret {secret_key}");
    let value = read_secret(&args.source, question, &args.output).await?;
    let encrypted = encrypt_for_engine(&api_client, &engine, value.as_bytes()).await?;
    let response = configuration_api::set_secret(
        api_client.config(),
        engine_param,
        app_name,
        secret_key,
        encrypted,
    )
    .await?;
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("{engine}/{app_name}: secret '{secret_key}' set",),
        &args.output,
    )
}
