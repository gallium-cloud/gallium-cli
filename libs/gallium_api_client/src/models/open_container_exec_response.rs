// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenContainerExecResponse {
    #[serde(rename = "wsUrl")]
    pub ws_url: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: chrono::DateTime<chrono::FixedOffset>,
}

impl OpenContainerExecResponse {
    pub fn new(
        ws_url: String,
        expires_at: chrono::DateTime<chrono::FixedOffset>,
    ) -> OpenContainerExecResponse {
        OpenContainerExecResponse { ws_url, expires_at }
    }
}
