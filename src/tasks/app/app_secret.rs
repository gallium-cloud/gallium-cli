use crate::args::GlobalArguments;
use crate::helpers::async_util::blocking;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::encrypt::encrypt_for_engine;
use crate::helpers::engine::app_engine;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::task_common::error::{
    SecretNotDeclaredSnafu, SecretValueRequiredSnafu, TaskError, UserInputInvalidSnafu,
};
use gallium_api_client::apis::{applications_api, configuration_api};
use gallium_api_client::models::{ConfiguredInput, InputType};
use snafu::{OptionExt, ResultExt, ensure};
use std::io::IsTerminal;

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

    let value = match args.source.read_text().await? {
        Some(text) => trim_final_line_ending(text),
        None => prompt(secret_key, &args.output).await?,
    };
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

async fn prompt(key: &str, output: &OutputArgs) -> Result<String, TaskError> {
    ensure!(
        !output.is_json() && std::io::stdin().is_terminal(),
        SecretValueRequiredSnafu
    );
    let question = format!("Value of secret {key}");
    blocking("read secret", move || {
        dialoguer::Password::new()
            .with_prompt(question)
            .interact()
            .context(UserInputInvalidSnafu { field: "value" })
    })
    .await
}

fn trim_final_line_ending(mut text: String) -> String {
    if text.ends_with('\n') {
        text.pop();
        if text.ends_with('\r') {
            text.pop();
        }
    }
    text
}
