use crate::task_common::error::TaskError;
use gallium_api_client::models::GalliumLoginResponse;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize, Clone)]
pub struct KnownAccount {
    pub email: String,
    pub known_orgs: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub api_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub console_url: Option<String>,
}

impl KnownAccount {
    pub fn matches(&self, other: &Self) -> bool {
        self.email == other.email && self.api_url == other.api_url
    }
}

impl TryFrom<GalliumLoginResponse> for KnownAccount {
    type Error = TaskError;

    fn try_from(value: GalliumLoginResponse) -> Result<Self, Self::Error> {
        let Some(Some(email)) = value.user.map(|user| user.email) else {
            return Err(TaskError::InvalidState {
                reason: "Login response missing email",
            });
        };
        let known_orgs = value
            .available_orgs
            .unwrap_or(vec![])
            .into_iter()
            .map(|o| o.slug)
            .collect::<BTreeSet<_>>();

        Ok(KnownAccount {
            email,
            known_orgs,
            api_url: None,
            console_url: None,
        })
    }
}
