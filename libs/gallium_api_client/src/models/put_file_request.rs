// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct PutFileRequest {
    #[serde(rename = "keyId")]
    pub key_id: String,
    #[serde(rename = "encryptedPayloadBase64")]
    pub encrypted_payload_base64: String,
    #[serde(rename = "sha256", skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
}

impl PutFileRequest {
    pub fn new(key_id: String, encrypted_payload_base64: String) -> PutFileRequest {
        PutFileRequest {
            key_id,
            encrypted_payload_base64,
            sha256: None,
        }
    }
}
