// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConfiguredInput {
    #[serde(rename = "type")]
    pub r#type: models::InputType,
    #[serde(rename = "value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(rename = "set")]
    pub set: bool,
    #[serde(rename = "change")]
    pub change: models::Change,
    #[serde(rename = "running", skip_serializing_if = "Option::is_none")]
    pub running: Option<models::LockedInput>,
    #[serde(rename = "consumers")]
    pub consumers: Vec<String>,
}

impl ConfiguredInput {
    pub fn new(
        r#type: models::InputType,
        set: bool,
        change: models::Change,
        consumers: Vec<String>,
    ) -> ConfiguredInput {
        ConfiguredInput {
            r#type,
            value: None,
            set,
            change,
            running: None,
            consumers,
        }
    }
}
