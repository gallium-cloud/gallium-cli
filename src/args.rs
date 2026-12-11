use crate::api::ApiClient;
use crate::api::auth_session::AuthSession;
use crate::helpers::config::{Config, DEFAULT_API_URL, KnownAccount};
use crate::helpers::dotfile::read_dotfile;
use crate::task_common::error::TaskError;
use chrono::Duration;
use std::sync::Arc;

#[derive(clap::Parser)]
#[command(name = env!("CARGO_BIN_NAME"), version, arg_required_else_help = true)]
pub struct Invocation {
    #[command(flatten)]
    pub global_args: GlobalArguments,

    #[command(subcommand)]
    pub action: Option<Action>,
}

#[derive(clap::Args)]
pub struct GlobalArguments {
    /// Specify the org slug of the organisation to work with
    #[arg(
        long = "org",
        global = true,
        default_missing_value = Option::None
    )]
    pub gallium_org: Option<String>,

    #[clap(long, hide = true, default_value_t = 120)]
    pub token_expiry_margin_seconds: i64,
}

#[derive(clap::Subcommand)]
pub enum Action {
    #[command(flatten)]
    Generated(crate::generated::GeneratedAction),

    #[clap(hide = true)]
    DlQemuImg,

    #[clap(hide = true)]
    Proxy(crate::tasks_internal::proxy::ProxyArguments),

    /// Work with Gallium container engine AppSpec documents
    #[command(subcommand, visible_alias = "appspec")]
    AppSpec(crate::tasks::appspec::AppSpecCommand),

    /// Export virtual disks from a Gallium deployment
    Export(crate::tasks::export::ExportArguments),

    /// Import virtual disks into a Gallium deployment
    Import(crate::tasks::import::ImportArguments),

    /// Login to your Gallium account
    Login(crate::tasks::login::LoginArguments),

    /// Clear saved login token
    Logout,

    /// Manage Gallium organisations
    #[command(subcommand, visible_alias = "orgs")]
    Org(crate::tasks::org::OrgCommand),

    /// SSH to an instance on a Gallium server
    Ssh(crate::tasks::ssh::SshArguments),

    /// Print current user/org status
    Status,

    /// Print version information
    Version,
}

impl GlobalArguments {
    pub async fn build_unauthed_api_client(&self) -> Result<Arc<ApiClient>, TaskError> {
        let account = Config::load()
            .await?
            .and_then(|config| config.find_known_account(self.gallium_org.as_deref()).ok())
            .map(|(account, _)| account);
        let api_url = account
            .as_ref()
            .map_or(DEFAULT_API_URL, KnownAccount::api_url);

        ApiClient::new(&parse_url(api_url)?).map_err(initialize_error)
    }

    pub async fn build_authed_api_client(&self) -> Result<Arc<ApiClient>, TaskError> {
        let mut config = Config::load().await?.ok_or(TaskError::NotLoggedIn)?;

        let (client, config_changed) = self
            .build_authed_api_client_with(&mut config, self.gallium_org.as_deref())
            .await?;
        if config_changed {
            config.save().await?;
        }

        Ok(client)
    }

    pub async fn build_authed_api_client_with(
        &self,
        config: &mut Config,
        requested_org: Option<&str>,
    ) -> Result<(Arc<ApiClient>, bool), TaskError> {
        let (account, org_slug) = config.find_known_account(requested_org)?;

        let api_url = account.api_url();

        let refresh_token = read_dotfile()
            .await?
            .refresh_tokens
            .remove(api_url)
            .ok_or(TaskError::NotLoggedIn)?;

        let session = AuthSession::builder()
            .refresh_token(refresh_token)
            .org_slug(org_slug)
            .token_expiry_margin(Duration::seconds(self.token_expiry_margin_seconds))
            .build();

        let client =
            ApiClient::with_session(&parse_url(api_url)?, session).map_err(initialize_error)?;

        let login_response = client.refresh_session().await.map_err(initialize_error)?;
        let config_changed = login_response
            .available_org_slugs()
            .is_some_and(|known_orgs| config.update_known_orgs(&account, known_orgs));

        Ok((client, config_changed))
    }
}

fn initialize_error(e: crate::api::errors::ApiClientError) -> TaskError {
    TaskError::Initialize {
        name: "api client",
        source: Box::new(e),
    }
}

pub fn parse_url(url: &str) -> Result<url::Url, TaskError> {
    url.parse()
        .map_err(|e: url::ParseError| TaskError::Initialize {
            name: "api client",
            source: Box::new(e),
        })
}
