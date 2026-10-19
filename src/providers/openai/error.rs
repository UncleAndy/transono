//! OpenAI API error types shared by Realtime and Translation backends.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// OpenAI API error payload returned on the wire or mapped locally.
#[derive(Debug, Serialize, Deserialize, Error)]
pub enum OpenAiError {
    /// Unclassified OpenAI error message.
    #[error("OpenAI error: {0}")]
    Other(String),
}

/// The `error` object of an `{"type":"error"}` server event.
///
/// The wire shape is a map of several keys, so it cannot be modelled as an enum:
/// serde would ask for a map with a single key and fail before the reader ever
/// sees what the server complained about.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ApiErrorBody {
    /// Error class, e.g. `invalid_request_error`.
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    /// Machine-readable code, when the server sends one.
    #[serde(default)]
    pub code: Option<String>,
    /// Human-readable message: the one line worth printing.
    #[serde(default)]
    pub message: Option<String>,
    /// Request parameter the error is about.
    #[serde(default)]
    pub param: Option<String>,
    /// Id of the event the error belongs to.
    #[serde(default)]
    pub event_id: Option<String>,
}

impl ApiErrorBody {
    /// The message with the code in brackets, or whatever part is present.
    pub fn summary(&self) -> String {
        let code = self
            .code
            .as_deref()
            .or(self.kind.as_deref())
            .map(|code| format!(" [{code}]"))
            .unwrap_or_default();
        let message = self.message.as_deref().unwrap_or("no message");
        match self.param.as_deref() {
            Some(param) => format!("{message}{code} (param: {param})"),
            None => format!("{message}{code}"),
        }
    }
}

impl std::fmt::Display for ApiErrorBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.summary())
    }
}

/// A frame cut down to a printable length, for error messages.
pub fn brief_frame(text: &str) -> String {
    const LIMIT: usize = 300;
    let mut out: String = text.chars().take(LIMIT).collect();
    if text.chars().count() > LIMIT {
        out.push('…');
    }
    out
}
