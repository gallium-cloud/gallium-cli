// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptionKey {
    #[serde(rename = "keyId")]
    pub key_id: String,
    #[serde(rename = "recipient")]
    pub recipient: String,
}

impl EncryptionKey {
    pub fn new(key_id: String, recipient: String) -> EncryptionKey {
        EncryptionKey { key_id, recipient }
    }
}
