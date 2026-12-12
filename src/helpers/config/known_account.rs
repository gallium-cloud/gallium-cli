use crate::helpers::credentials::CredentialStore;
use crate::task_common::error::TaskError;
use crate::tasks::login::LoginArguments;
use gallium_api_client::models::GalliumLoginResponse;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const DEFAULT_API_URL: &str = "https://api.gallium.cloud";
pub const DEFAULT_CONSOLE_URL: &str = "https://console.gallium.cloud";

#[derive(Serialize, Deserialize, Clone)]
pub struct KnownAccount {
    pub email: String,
    pub known_orgs: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub console_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credential_store: Option<CredentialStore>,
}

impl KnownAccount {
    pub fn from_login(
        response: &GalliumLoginResponse,
        args: &LoginArguments,
    ) -> Result<Self, TaskError> {
        let Some(email) = response.user.as_ref().and_then(|user| user.email.clone()) else {
            return Err(TaskError::InvalidState {
                reason: "Login response missing email",
            });
        };

        Ok(KnownAccount {
            email,
            known_orgs: response.available_org_slugs().unwrap_or_default(),
            api_url: args.stored_api_url(),
            console_url: args.stored_console_url(),
            credential_store: None,
        })
    }

    pub fn matches(&self, other: &Self) -> bool {
        self.email == other.email && self.api_url == other.api_url
    }

    pub fn api_url(&self) -> &str {
        self.api_url.as_deref().unwrap_or(DEFAULT_API_URL)
    }
}
