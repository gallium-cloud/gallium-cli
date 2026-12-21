// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfiguredFile {
    #[serde(rename = "change")]
    pub change: models::Change,
    #[serde(rename = "size", skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(rename = "sha256", skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(rename = "running", skip_serializing_if = "Option::is_none")]
    pub running: Option<models::LockedFile>,
}

impl ConfiguredFile {
    pub fn new(change: models::Change) -> ConfiguredFile {
        ConfiguredFile {
            change,
            size: None,
            sha256: None,
            running: None,
        }
    }
}
