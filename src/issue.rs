use serde::Serialize;

/// A single format problem found while rendering or validating.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Issue {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<usize>,
    pub stream: String,
    pub code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub message: String,
    pub fix: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub raw: Option<String>,
}

impl Issue {
    pub fn new(
        line: Option<usize>,
        stream: &str,
        code: &str,
        path: Option<&str>,
        message: impl Into<String>,
        fix: impl Into<String>,
        raw: Option<&str>,
    ) -> Self {
        Self {
            line,
            stream: stream.to_string(),
            code: code.to_string(),
            path: path.map(str::to_string),
            message: message.into(),
            fix: fix.into(),
            raw: raw.map(str::to_string),
        }
    }

    pub fn is_warning_code(code: &str) -> bool {
        matches!(code, "newer_schema" | "stderr_plain_text")
    }
}

pub const SCHEMA_VERSION: &str = "0.1";
pub const RESULT_VERSION: &str = "0.1";
