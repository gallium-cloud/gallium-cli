// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegistryCredentialList {
    #[serde(rename = "items")]
    pub items: Vec<models::RegistryCredentialSummary>,
}

impl RegistryCredentialList {
    pub fn new(items: Vec<models::RegistryCredentialSummary>) -> RegistryCredentialList {
        RegistryCredentialList { items }
    }
}
