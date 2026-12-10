use serde::{Deserialize, Serialize};
use std::fmt;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JffErrorKind {
    #[serde(rename = "JFFParseError")]
    Parse,
    #[serde(rename = "JFFSerializeError")]
    Serialize,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JffError {
    pub kind: JffErrorKind,
    pub message: String,
}
impl JffError {
    pub fn parse(message: impl Into<String>) -> Self {
        Self {
            kind: JffErrorKind::Parse,
            message: message.into(),
        }
    }
    pub fn serialize(message: impl Into<String>) -> Self {
        Self {
            kind: JffErrorKind::Serialize,
            message: message.into(),
        }
    }
}
impl fmt::Display for JffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for JffError {}
pub type Result<T> = std::result::Result<T, JffError>;
