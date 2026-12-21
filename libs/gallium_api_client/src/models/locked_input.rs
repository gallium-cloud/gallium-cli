// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct LockedInput {
    #[serde(rename = "type")]
    pub r#type: models::InputType,
    #[serde(rename = "value", skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl LockedInput {
    pub fn new(r#type: models::InputType) -> LockedInput {
        LockedInput {
            r#type,
            value: None,
        }
    }
}
