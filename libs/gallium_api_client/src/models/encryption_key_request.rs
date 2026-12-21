// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptionKeyRequest {
    #[serde(rename = "expiration", skip_serializing_if = "Option::is_none")]
    pub expiration: Option<chrono::DateTime<chrono::FixedOffset>>,
}

impl EncryptionKeyRequest {
    pub fn new() -> EncryptionKeyRequest {
        EncryptionKeyRequest { expiration: None }
    }
}
