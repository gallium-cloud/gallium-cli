// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Application {
    #[serde(rename = "metadata")]
    pub metadata: models::ApplicationMetadata,
    #[serde(rename = "spec", deserialize_with = "Option::deserialize")]
    pub spec: Option<serde_json::Value>,
    #[serde(rename = "configuration")]
    pub configuration: models::Configuration,
    #[serde(rename = "status")]
    pub status: models::ApplicationStatus,
}

impl Application {
    pub fn new(
        metadata: models::ApplicationMetadata,
        spec: Option<serde_json::Value>,
        configuration: models::Configuration,
        status: models::ApplicationStatus,
    ) -> Application {
        Application {
            metadata,
            spec,
            configuration,
            status,
        }
    }
}
