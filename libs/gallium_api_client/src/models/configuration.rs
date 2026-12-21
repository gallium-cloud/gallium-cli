// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Configuration {
    #[serde(rename = "inputs")]
    pub inputs: std::collections::HashMap<String, models::ConfiguredInput>,
    #[serde(rename = "files")]
    pub files: std::collections::HashMap<String, models::ConfiguredFile>,
    #[serde(rename = "ingresses")]
    pub ingresses: std::collections::HashMap<String, models::ConfiguredIngress>,
}

impl Configuration {
    pub fn new(
        inputs: std::collections::HashMap<String, models::ConfiguredInput>,
        files: std::collections::HashMap<String, models::ConfiguredFile>,
        ingresses: std::collections::HashMap<String, models::ConfiguredIngress>,
    ) -> Configuration {
        Configuration {
            inputs,
            files,
            ingresses,
        }
    }
}
