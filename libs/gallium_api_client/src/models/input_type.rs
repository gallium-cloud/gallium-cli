// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

///
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum InputType {
    #[serde(rename = "string")]
    String,
    #[serde(rename = "secret")]
    Secret,
    #[serde(rename = "random_pw")]
    RandomPw,
    #[serde(untagged)]
    UnknownValue(String),
}

impl std::fmt::Display for InputType {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::String => write!(f, "string"),
            Self::Secret => write!(f, "secret"),
            Self::RandomPw => write!(f, "random_pw"),
            Self::UnknownValue(value) => write!(f, "{value}"),
        }
    }
}

impl Default for InputType {
    fn default() -> InputType {
        Self::String
    }
}
