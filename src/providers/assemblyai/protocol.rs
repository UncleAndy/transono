//! AssemblyAI streaming JSON event types and helpers.

use serde::Deserialize;
use serde_json::Value;

use crate::core::error::{ProtocolError, Result};

/// Decode an AssemblyAI streaming server message.
pub fn decode_event(text: &str) -> Result<AssemblyAiEvent> {
    serde_json::from_str(text).map_err(|e| {
        ProtocolError::Other(format!(
            "{}: {}",
            e,
            text.chars().take(300).collect::<String>()
        ))
        .into()
    })
}

/// AssemblyAI streaming server event.
#[derive(Debug, Deserialize, Default)]
pub struct AssemblyAiEvent {
    /// Event type (`Begin`, `Turn`, `LLMGatewayResponse`, ...).
    #[serde(rename = "type", default)]
    pub event_type: String,
    /// Current transcript text for `Turn` events.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Whether a `Turn` is finalized.
    #[serde(default)]
    pub end_of_turn: bool,
    /// Turn sequence number.
    #[serde(default)]
    pub turn_order: Option<u32>,
    /// LLM Gateway chat completion payload.
    #[serde(default)]
    pub data: Option<Value>,
    /// Error payload.
    #[serde(default)]
    pub error: Option<Value>,
}

impl AssemblyAiEvent {
    /// Extract translated text from an `LLMGatewayResponse` payload.
    pub fn translation_text(&self) -> Option<String> {
        let content = self
            .data
            .as_ref()?
            .get("choices")?
            .as_array()?
            .first()?
            .get("message")?
            .get("content")?
            .as_str()?;
        let trimmed = content.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }

    /// Format an error payload for display.
    pub fn error_summary(&self) -> String {
        match &self.error {
            Some(Value::String(message)) => message.clone(),
            Some(value) => value
                .get("message")
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .unwrap_or_else(|| value.to_string()),
            None => "AssemblyAI error".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_event_decodes_transcript() {
        let event = decode_event(
            r#"{"type":"Turn","turn_order":0,"end_of_turn":true,"transcript":"Hello"}"#,
        )
        .expect("decodes");
        assert_eq!(event.event_type, "Turn");
        assert_eq!(event.transcript.as_deref(), Some("Hello"));
        assert!(event.end_of_turn);
    }

    #[test]
    fn llm_gateway_response_extracts_translation() {
        let event = decode_event(
            r#"{"type":"LLMGatewayResponse","turn_order":2,"data":{"choices":[{"message":{"role":"assistant","content":" Hola "}}]}}"#,
        )
        .expect("decodes");
        assert_eq!(event.translation_text().as_deref(), Some("Hola"));
    }

    #[test]
    fn error_event_summarizes() {
        let event =
            decode_event(r#"{"type":"Error","error":{"message":"bad key"}}"#).expect("decodes");
        assert_eq!(event.error_summary(), "bad key");
    }
}
