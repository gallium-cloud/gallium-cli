// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfiguredIngress {
    #[serde(
        rename = "rule",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub rule: Option<Option<serde_json::Value>>,
    #[serde(rename = "set")]
    pub set: bool,
    #[serde(rename = "valid")]
    pub valid: bool,
    #[serde(rename = "change")]
    pub change: models::Change,
    #[serde(
        rename = "running",
        default,
        with = "::serde_with::rust::double_option",
        skip_serializing_if = "Option::is_none"
    )]
    pub running: Option<Option<serde_json::Value>>,
}

impl ConfiguredIngress {
    pub fn new(set: bool, valid: bool, change: models::Change) -> ConfiguredIngress {
        ConfiguredIngress {
            rule: None,
            set,
            valid,
            change,
            running: None,
        }
    }
}
