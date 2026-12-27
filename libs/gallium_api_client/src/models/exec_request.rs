// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExecRequest {
    #[serde(rename = "command")]
    pub command: Vec<String>,
}

impl ExecRequest {
    pub fn new(command: Vec<String>) -> ExecRequest {
        ExecRequest { command }
    }
}
