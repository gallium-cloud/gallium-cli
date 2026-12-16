use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::engine::app_engine;
use crate::helpers::output::{OutputArgs, render_result};
use crate::task_common::error::{DuplicateInputSnafu, TaskError};
use gallium_api_client::apis::engines_api;
use snafu::ensure;
use std::collections::HashMap;

#[derive(clap::Subcommand)]
pub(crate) enum AppInputCommand {
    /// Set the values of string inputs
    Set(SetArguments),
}

#[derive(clap::Args)]
pub(crate) struct SetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Inputs to set
    #[arg(required = true, value_name = "KEY=VALUE", value_parser = parse_input)]
    inputs: Vec<(String, String)>,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    output: OutputArgs,
}

pub(crate) async fn app_input_main(
    global_args: &GlobalArguments,
    command: AppInputCommand,
) -> Result<(), TaskError> {
    match command {
        AppInputCommand::Set(args) => set(global_args, args).await,
    }
}

async fn set(global_args: &GlobalArguments, args: SetArguments) -> Result<(), TaskError> {
    let values = input_values(args.inputs)?;
    let count = match values.len() {
        1 => "1 input".to_string(),
        count => format!("{count} inputs"),
    };

    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let response = engines_api::set_inputs(
        api_client.config(),
        crate::api::path_param(&engine)?,
        crate::api::path_param(&args.name)?,
        values,
    )
    .await?;
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!(
            "Set {count} of app {} on engine {engine}. Deploy the app to apply the change.",
            args.name
        ),
        &args.output,
    )
}

fn parse_input(pair: &str) -> Result<(String, String), String> {
    match pair.split_once('=') {
        Some((key, value)) if !key.is_empty() => Ok((key.to_string(), value.to_string())),
        _ => Err("expected KEY=VALUE".to_string()),
    }
}

fn input_values(pairs: Vec<(String, String)>) -> Result<HashMap<String, String>, TaskError> {
    let mut values = HashMap::new();
    for (key, value) in pairs {
        ensure!(!values.contains_key(&key), DuplicateInputSnafu { key });
        values.insert(key, value);
    }
    Ok(values)
}
