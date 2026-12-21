// Generated from the Gallium OpenAPI specs. Do not edit.

use crate::models;
use serde::{Deserialize, Serialize};

///
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Change {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "new")]
    New,
    #[serde(rename = "updated")]
    Updated,
    #[serde(rename = "removed")]
    Removed,
    #[serde(untagged)]
    UnknownValue(String),
}

impl std::fmt::Display for Change {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Self::None => write!(f, "none"),
            Self::New => write!(f, "new"),
            Self::Updated => write!(f, "updated"),
            Self::Removed => write!(f, "removed"),
            Self::UnknownValue(value) => write!(f, "{value}"),
        }
    }
}

impl Default for Change {
    fn default() -> Change {
        Self::None
    }
}
