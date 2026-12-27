// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::args::GlobalArguments;
use crate::task_common::error::TaskError;

pub mod app_delete;
pub mod app_deploy;
pub mod app_discard;
pub mod app_get;
pub mod app_ingress_list;
pub mod app_list;
pub mod app_logs;
pub mod app_new;
pub mod app_registry_list;
pub mod app_restart;
pub mod app_spec_update;
pub mod app_start;
pub mod app_stop;
pub mod engine_list;
pub mod engine_registry_list;
pub mod engine_status;

#[derive(clap::Subcommand)]
pub enum GeneratedAction {
    /// Manage container engine applications
    #[command(subcommand, visible_alias = "apps")]
    App(AppCommand),
    /// Manage container engines
    #[command(subcommand, visible_alias = "engines")]
    Engine(EngineCommand),
}

#[derive(clap::Subcommand)]
pub enum AppCommand {
    /// List the apps in your Gallium org
    List(app_list::Args),
    /// Delete an app
    #[command(visible_alias = "rm")]
    Delete(app_delete::Args),
    /// Deploy an app
    ///
    /// Deploy any staged changes to the running container engine app.
    /// The application may become unavailable during deployment.
    Deploy(app_deploy::Args),
    /// Discard any staged changes
    ///
    /// Resets the app's working definition to match what's currently running
    Discard(app_discard::Args),
    /// Show a container engine app
    Get(app_get::Args),
    /// Print the logs for an app's container
    Logs(app_logs::Args),
    /// Run a command in a container
    Exec(crate::tasks::app::app_exec::ExecArguments),
    /// Create a new container engine app
    #[command(visible_alias = "create")]
    New(app_new::Args),
    /// Completely stop a running app
    Stop(app_stop::Args),
    /// Start up a previously stopped app
    Start(app_start::Args),
    /// Restart a container
    Restart(app_restart::Args),
    /// Manage an app's input variables
    #[command(subcommand, visible_alias = "inputs")]
    Input(AppInputCommand),
    /// Manage an app's secrets
    #[command(subcommand, visible_alias = "secrets")]
    Secret(AppSecretCommand),
    /// Manage an app's files
    #[command(subcommand, visible_alias = "files")]
    File(AppFileCommand),
    /// Manage an app's ingresses
    #[command(subcommand, visible_alias = "ingresses")]
    Ingress(AppIngressCommand),
    /// Manage an app's AppSpec
    #[command(subcommand)]
    Spec(AppSpecCommand),
    /// Container registry credentials for an app
    #[command(subcommand, visible_aliases = ["registries", "cr"])]
    Registry(AppRegistryCommand),
}

#[derive(clap::Subcommand)]
pub enum AppInputCommand {
    /// Set the values of string inputs
    Set(crate::tasks::app::app_input::SetArguments),
}

#[derive(clap::Subcommand)]
pub enum AppSecretCommand {
    /// Set the value of a secret input
    Set(crate::tasks::app::app_secret::SetArguments),
}

#[derive(clap::Subcommand)]
pub enum AppFileCommand {
    /// Set the contents of a file
    ///
    /// Stage new contents for a file declared in the AppSpec
    Set(crate::tasks::app::app_file::SetArguments),
}

#[derive(clap::Subcommand)]
pub enum AppIngressCommand {
    /// List the ingresses of an app
    ///
    /// Shows the rule of each ingress in the app's working definition
    List(app_ingress_list::Args),
    /// Configure an ingress
    ///
    /// Configures how inbound connections should be routed to the app
    Set(crate::tasks::app::app_ingress::SetArguments),
    /// Remove an ingress configuration
    Unset(crate::tasks::app::app_ingress::UnsetArguments),
}

#[derive(clap::Subcommand)]
pub enum AppSpecCommand {
    /// Print the AppSpec of an app
    ///
    /// Prints the app's working definition, including any staged changes
    Get(crate::tasks::app::app_spec::GetArguments),
    /// Validate an AppSpec file
    ///
    /// Alias of `ga app-spec validate`
    Validate(crate::tasks::appspec::ValidateArguments),
    /// Update the AppSpec of an app
    ///
    /// Stage an updated version of the app's AppSpec into its working definition
    Update(app_spec_update::Args),
}

#[derive(clap::Subcommand)]
pub enum AppRegistryCommand {
    /// List app-level container registry configuration
    List(app_registry_list::Args),
    /// Store registry credentials
    ///
    /// Stores a username and password credential to pull containers from a private registry,
    /// scoped to a specific app
    Login(crate::tasks::registry::AppLoginArguments),
}

#[derive(clap::Subcommand)]
pub enum EngineCommand {
    /// List the container engines in your Gallium org
    List(engine_list::Args),
    /// Show the status of a container engine
    Status(engine_status::Args),
    /// Engine-wide container registry credentials
    #[command(subcommand, visible_aliases = ["registries", "cr"])]
    Registry(EngineRegistryCommand),
}

#[derive(clap::Subcommand)]
pub enum EngineRegistryCommand {
    /// List engine-wide container registry configuration
    List(engine_registry_list::Args),
    /// Store registry credentials
    ///
    /// Stores a username and password credential to pull containers from a private registry,
    /// usable by all apps on the engine
    Login(crate::tasks::registry::EngineLoginArguments),
}

pub async fn run(global_args: &GlobalArguments, action: GeneratedAction) -> Result<(), TaskError> {
    match action {
        GeneratedAction::App(command) => match command {
            AppCommand::List(args) => app_list::run(global_args, args).await,
            AppCommand::Delete(args) => app_delete::run(global_args, args).await,
            AppCommand::Deploy(args) => app_deploy::run(global_args, args).await,
            AppCommand::Discard(args) => app_discard::run(global_args, args).await,
            AppCommand::Get(args) => app_get::run(global_args, args).await,
            AppCommand::Logs(args) => app_logs::run(global_args, args).await,
            AppCommand::Exec(args) => crate::tasks::app::app_exec::exec(global_args, args).await,
            AppCommand::New(args) => app_new::run(global_args, args).await,
            AppCommand::Stop(args) => app_stop::run(global_args, args).await,
            AppCommand::Start(args) => app_start::run(global_args, args).await,
            AppCommand::Restart(args) => app_restart::run(global_args, args).await,
            AppCommand::Input(command) => match command {
                AppInputCommand::Set(args) => {
                    crate::tasks::app::app_input::set(global_args, args).await
                }
            },
            AppCommand::Secret(command) => match command {
                AppSecretCommand::Set(args) => {
                    crate::tasks::app::app_secret::set(global_args, args).await
                }
            },
            AppCommand::File(command) => match command {
                AppFileCommand::Set(args) => {
                    crate::tasks::app::app_file::set(global_args, args).await
                }
            },
            AppCommand::Ingress(command) => match command {
                AppIngressCommand::List(args) => app_ingress_list::run(global_args, args).await,
                AppIngressCommand::Set(args) => {
                    crate::tasks::app::app_ingress::set(global_args, args).await
                }
                AppIngressCommand::Unset(args) => {
                    crate::tasks::app::app_ingress::unset(global_args, args).await
                }
            },
            AppCommand::Spec(command) => match command {
                AppSpecCommand::Get(args) => {
                    crate::tasks::app::app_spec::get(global_args, args).await
                }
                AppSpecCommand::Validate(args) => {
                    crate::tasks::appspec::validate(global_args, args).await
                }
                AppSpecCommand::Update(args) => app_spec_update::run(global_args, args).await,
            },
            AppCommand::Registry(command) => match command {
                AppRegistryCommand::List(args) => app_registry_list::run(global_args, args).await,
                AppRegistryCommand::Login(args) => {
                    crate::tasks::registry::app_login(global_args, args).await
                }
            },
        },
        GeneratedAction::Engine(command) => match command {
            EngineCommand::List(args) => engine_list::run(global_args, args).await,
            EngineCommand::Status(args) => engine_status::run(global_args, args).await,
            EngineCommand::Registry(command) => match command {
                EngineRegistryCommand::List(args) => {
                    engine_registry_list::run(global_args, args).await
                }
                EngineRegistryCommand::Login(args) => {
                    crate::tasks::registry::engine_login(global_args, args).await
                }
            },
        },
    }
}
