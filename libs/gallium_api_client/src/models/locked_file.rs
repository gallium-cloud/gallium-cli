// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct LockedFile {
    #[serde(rename = "size")]
    pub size: u64,
    #[serde(rename = "sha256")]
    pub sha256: String,
}

impl LockedFile {
    pub fn new(size: u64, sha256: String) -> LockedFile {
        LockedFile { size, sha256 }
    }
}
