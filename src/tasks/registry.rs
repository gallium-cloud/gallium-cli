use crate::api::ApiClient;
use crate::args::GlobalArguments;
use crate::helpers::async_util::blocking;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::encrypt::encrypt_for_engine;
use crate::helpers::engine::app_engine;
use crate::helpers::file_arg::FileArg;
use crate::helpers::output::{OutputArgs, render_result};
use crate::helpers::secret_input::read_secret;
use crate::helpers::validation::is_hostname;
use crate::task_common::error::{
    RegistryInvalidSnafu, TaskError, UserInputInvalidSnafu, UsernameRequiredSnafu,
};
use base64::Engine;
use gallium_api_client::apis::registry_credentials_api;
use gallium_api_client::models::RegistryCredential;
use serde_json::{Value, json};
use snafu::{ResultExt, ensure};
use std::io::IsTerminal;

const MAX_REGISTRY_LENGTH: usize = 200;

#[derive(clap::Args)]
pub(crate) struct EngineLoginArguments {
    /// Slug of the container engine
    slug: String,
    /// Name of the registry (e.g. docker.io, ghcr.io)
    registry: String,
    #[command(flatten)]
    login: LoginArguments,
}

#[derive(clap::Args)]
pub(crate) struct AppLoginArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Name of the registry (e.g. docker.io, ghcr.io)
    registry: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    login: LoginArguments,
}

#[derive(clap::Args)]
#[command(mut_arg(
    FileArg::FROM_FILE,
    FileArg::help("File containing the registry password")
))]
#[command(mut_arg(
    FileArg::FROM_STDIN,
    FileArg::help("Read registry password from stdin")
))]
struct LoginArguments {
    /// Username for the registry
    #[arg(short, long)]
    username: Option<String>,
    #[command(flatten)]
    source: FileArg,
    #[command(flatten)]
    output: OutputArgs,
}

enum Scope {
    Engine,
    App(String),
}

impl Scope {
    fn to_json(&self) -> Value {
        match self {
            Scope::Engine => json!({ "type": "Engine" }),
            Scope::App(name) => json!({ "type": "Application", "appName": name }),
        }
    }

    fn describe(&self, engine: &str) -> String {
        match self {
            Scope::Engine => engine.to_string(),
            Scope::App(name) => format!("{engine}/{name}"),
        }
    }
}

pub(crate) async fn engine_login(
    global_args: &GlobalArguments,
    args: EngineLoginArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    login(
        &api_client,
        &args.slug,
        Scope::Engine,
        &args.registry,
        args.login,
    )
    .await
}

pub(crate) async fn app_login(
    global_args: &GlobalArguments,
    args: AppLoginArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.login.output,
    )
    .await?;
    login(
        &api_client,
        &engine,
        Scope::App(args.name),
        &args.registry,
        args.login,
    )
    .await
}

async fn login(
    api_client: &ApiClient,
    engine: &str,
    scope: Scope,
    registry: &str,
    args: LoginArguments,
) -> Result<(), TaskError> {
    let registry = registry.trim().to_lowercase();
    ensure!(
        registry.len() <= MAX_REGISTRY_LENGTH && is_hostname(&registry),
        RegistryInvalidSnafu { registry }
    );
    let username = match args.username {
        Some(username) => username,
        None => prompt_username(&args.output).await?,
    };
    ensure!(
        !username.is_empty() && !username.contains(':'),
        crate::task_common::error::UserInputInvalidValueReasonSnafu {
            val: username,
            field: "username",
            reason: "must not be empty or contain ':'",
        }
    );
    let password = read_secret(
        &args.source,
        format!("Password for {username}"),
        &args.output,
    )
    .await?;
    ensure!(
        !password.is_empty(),
        crate::task_common::error::UserInputInvalidValueReasonSnafu {
            val: String::new(),
            field: "password",
            reason: "must not be empty",
        }
    );

    let auth = base64::engine::general_purpose::STANDARD.encode(format!("{username}:{password}"));
    let encrypted = encrypt_for_engine(api_client, engine, auth.as_bytes()).await?;
    let credential = RegistryCredential {
        scope: Some(scope.to_json()),
        registry: registry.clone(),
        credential: Some(json!({ "type": "BasicAuth", "auth": encrypted })),
    };
    let response = registry_credentials_api::set_registry_credential(
        api_client.config(),
        crate::api::path_param(engine)?,
        credential,
    )
    .await?;
    wait_for_cmd_completion(api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!(
            "{}: logged in to registry '{registry}' as {username}",
            scope.describe(engine)
        ),
        &args.output,
    )
}

async fn prompt_username(output: &OutputArgs) -> Result<String, TaskError> {
    ensure!(
        !output.is_json() && std::io::stdin().is_terminal(),
        UsernameRequiredSnafu
    );
    blocking("read username", || {
        dialoguer::Input::new()
            .with_prompt("Username")
            .interact_text()
            .context(UserInputInvalidSnafu { field: "username" })
    })
    .await
}
