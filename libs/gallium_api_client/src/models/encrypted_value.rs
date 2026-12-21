// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptedValue {
    #[serde(rename = "keyId")]
    pub key_id: String,
    #[serde(rename = "encryptedPayloadBase64")]
    pub encrypted_payload_base64: String,
}

impl EncryptedValue {
    pub fn new(key_id: String, encrypted_payload_base64: String) -> EncryptedValue {
        EncryptedValue {
            key_id,
            encrypted_payload_base64,
        }
    }
}
