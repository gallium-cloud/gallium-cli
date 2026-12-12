use crate::helpers::config::{DEFAULT_API_URL, DEFAULT_CONSOLE_URL};
use crate::helpers::credentials::CredentialStoreArguments;
use clap::ValueEnum;

#[derive(ValueEnum, Copy, Clone, Debug)]
pub enum LoginMethod {
    /// Confirm the login in the Gallium console through a web browser
    Browser,

    /// Provide username, password and OTP to the CLI directly
    Password,
}

#[derive(clap::Parser)]
pub struct LoginArguments {
    /// How the CLI should log you in
    #[arg(long, default_value = "browser")]
    pub method: LoginMethod,

    /// Don't open the browser automatically
    #[arg(long)]
    pub no_auto_open: bool,

    #[arg(long, default_value = DEFAULT_API_URL, hide = true)]
    api_url: String,

    #[arg(long, default_value = DEFAULT_CONSOLE_URL, hide = true)]
    console_url: String,

    #[clap(flatten)]
    pub cred_store: CredentialStoreArguments,
}

impl LoginArguments {
    pub fn api_url(&self) -> &str {
        self.api_url.trim_end_matches('/')
    }

    pub fn console_url(&self) -> &str {
        self.console_url.trim_end_matches('/')
    }

    pub fn stored_api_url(&self) -> Option<String> {
        if self.api_url != DEFAULT_API_URL {
            Some(self.api_url().to_string())
        } else {
            None
        }
    }

    pub fn stored_console_url(&self) -> Option<String> {
        if self.console_url != DEFAULT_CONSOLE_URL {
            Some(self.console_url().to_string())
        } else {
            None
        }
    }
}
