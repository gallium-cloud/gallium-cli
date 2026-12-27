// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegistryCredentialSummary {
    #[serde(rename = "scope", deserialize_with = "Option::deserialize")]
    pub scope: Option<serde_json::Value>,
    #[serde(rename = "registry")]
    pub registry: String,
    #[serde(
        rename = "issue",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub issue: Option<Option<serde_json::Value>>,
}

impl RegistryCredentialSummary {
    pub fn new(scope: Option<serde_json::Value>, registry: String) -> RegistryCredentialSummary {
        RegistryCredentialSummary {
            scope,
            registry,
            issue: None,
        }
    }
}
