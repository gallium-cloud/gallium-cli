// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct RegistryCredential {
    #[serde(rename = "scope", deserialize_with = "Option::deserialize")]
    pub scope: Option<serde_json::Value>,
    #[serde(rename = "registry")]
    pub registry: String,
    #[serde(rename = "credential", deserialize_with = "Option::deserialize")]
    pub credential: Option<serde_json::Value>,
}

impl RegistryCredential {
    pub fn new(
        scope: Option<serde_json::Value>,
        registry: String,
        credential: Option<serde_json::Value>,
    ) -> RegistryCredential {
        RegistryCredential {
            scope,
            registry,
            credential,
        }
    }
}
