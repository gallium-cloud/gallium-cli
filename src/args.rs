use crate::api::ApiClient;
use crate::api::auth_session::AuthSession;
use crate::helpers::config::Config;
use crate::helpers::config::KnownAccount;
use crate::helpers::dotfile::read_dotfile;
use crate::task_common::error::TaskError;
use chrono::Duration;
use std::sync::Arc;

const DEFAULT_API_URL: &str = "https://api.gallium.cloud/";

const DEFAULT_CONSOLE_URL: &str = "https://console.gallium.cloud/";

#[derive(clap::Parser)]
#[command(version, arg_required_else_help = true)]
pub struct Invocation {
    #[command(flatten)]
    pub global_args: GlobalArguments,

    #[command(subcommand)]
    pub action: Option<Action>,
}

#[derive(clap::Args)]
pub struct GlobalArguments {
    #[arg(long, default_value = DEFAULT_API_URL, hide = true)]
    api_url: String,

    #[arg(long, default_value = DEFAULT_CONSOLE_URL, hide = true)]
    console_url: String,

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

    /// Print version information
    Version,
}

impl GlobalArguments {
    pub fn get_api_url(&self) -> &str {
        self.api_url.strip_suffix("/").unwrap_or(&self.api_url)
    }

    /// The web console that approves browser logins.
    pub fn get_console_url(&self) -> &str {
        self.console_url
            .strip_suffix("/")
            .unwrap_or(&self.console_url)
    }

    pub fn build_unauthed_api_client(&self) -> Result<Arc<ApiClient>, TaskError> {
        ApiClient::new(&parse_url(self.get_api_url())?).map_err(initialize_error)
    }

    pub async fn build_authed_api_client(&self) -> Result<Arc<ApiClient>, TaskError> {
        let mut config = Config::load().await?.ok_or(TaskError::NotLoggedIn)?;

        let (account, org_slug) = config
            .find_known_account(self.gallium_org.as_deref())
            .ok_or(TaskError::NotLoggedIn)?;

        let api_url = account.api_url.as_deref().unwrap_or(self.get_api_url());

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
        let mut new_known_account: KnownAccount = login_response.try_into()?;

        if api_url != DEFAULT_API_URL {
            new_known_account.api_url = Some(api_url.to_string());
        }
        if self.console_url != DEFAULT_CONSOLE_URL {
            new_known_account.console_url = Some(self.console_url.to_string());
        }

        config.update_known_account(new_known_account).await?;

        Ok(client)
    }

    //TODO: this is a hack that should go away once the design is a bit more complete
    pub fn apply_configured_urls(&self, ka: &mut KnownAccount) {
        if self.api_url != DEFAULT_API_URL {
            ka.api_url = Some(self.get_api_url().to_string());
        } else {
            ka.api_url = None;
        }

        if self.console_url != DEFAULT_CONSOLE_URL {
            ka.console_url = Some(self.get_console_url().to_string());
        } else {
            ka.console_url = None;
        }
    }
}

fn initialize_error(e: crate::api::errors::ApiClientError) -> TaskError {
    TaskError::Initialize {
        name: "api client",
        source: Box::new(e),
    }
}

fn parse_url(url: &str) -> Result<url::Url, TaskError> {
    url.parse()
        .map_err(|e: url::ParseError| TaskError::Initialize {
            name: "api client",
            source: Box::new(e),
        })
}
