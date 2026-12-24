//! Gladia Live session-init request and server event types.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::{ProtocolError, Result};
use crate::providers::gladia::config::GladiaConfig;

/// Decode a Gladia Live WebSocket server event.
pub fn decode_event(text: &str) -> Result<GladiaEvent> {
    serde_json::from_str(text).map_err(|e| {
        ProtocolError::Other(format!(
            "{}: {}",
            e,
            text.chars().take(300).collect::<String>()
        ))
        .into()
    })
}

/// JSON body for `POST /v2/live`.
#[derive(Debug, Serialize)]
pub struct SessionInitRequest {
    encoding: &'static str,
    bit_depth: u32,
    sample_rate: u32,
    channels: u32,
    model: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_config: Option<LanguageConfig>,
    realtime_processing: RealtimeProcessing,
    messages_config: MessagesConfig,
}

impl SessionInitRequest {
    /// Build a session-init request from provider config.
    pub fn from_config(config: &GladiaConfig) -> Self {
        let language_config = config
            .source_language
            .as_ref()
            .map(|language| LanguageConfig {
                languages: vec![language.clone()],
            });
        Self {
            encoding: "wav/pcm",
            bit_depth: 16,
            sample_rate: config.input_sample_rate,
            channels: 1,
            model: "solaria-1",
            language_config,
            realtime_processing: RealtimeProcessing {
                translation: true,
                translation_config: TranslationConfig {
                    target_languages: vec![config.target_language.clone()],
                    model: config.translation_model.clone(),
                    match_original_utterances: true,
                },
            },
            messages_config: MessagesConfig {
                receive_partial_transcripts: true,
                receive_final_transcripts: true,
                receive_lifecycle_events: true,
            },
        }
    }
}

#[derive(Debug, Serialize)]
struct LanguageConfig {
    languages: Vec<String>,
}

#[derive(Debug, Serialize)]
struct RealtimeProcessing {
    translation: bool,
    translation_config: TranslationConfig,
}

#[derive(Debug, Serialize)]
struct TranslationConfig {
    target_languages: Vec<String>,
    model: String,
    match_original_utterances: bool,
}

#[derive(Debug, Serialize)]
struct MessagesConfig {
    receive_partial_transcripts: bool,
    receive_final_transcripts: bool,
    receive_lifecycle_events: bool,
}

/// Gladia Live WebSocket server event.
#[derive(Debug, Deserialize, Default)]
pub struct GladiaEvent {
    /// Event type (`transcript`, `translation`, `start_session`, ...).
    #[serde(rename = "type", default)]
    pub event_type: String,
    /// Event payload.
    #[serde(default)]
    pub data: Option<Value>,
    /// Error object or string.
    #[serde(default)]
    pub error: Option<Value>,
}

impl GladiaEvent {
    /// Extract transcript data: `(text, is_final)`.
    pub fn transcript(&self) -> Option<(String, bool)> {
        let data = self.data.as_ref()?;
        let text = data.get("utterance")?.get("text")?.as_str()?.to_string();
        let is_final = data
            .get("is_final")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Some((text, is_final))
    }

    /// Extract translated text from a `translation` event.
    pub fn translation(&self) -> Option<String> {
        let text = self
            .data
            .as_ref()?
            .get("translated_utterance")?
            .get("text")?
            .as_str()?
            .trim();
        if text.is_empty() {
            None
        } else {
            Some(text.to_string())
        }
    }

    /// Format an error payload for display.
    pub fn error_summary(&self) -> String {
        let value = self
            .error
            .as_ref()
            .or_else(|| self.data.as_ref().and_then(|d| d.get("error")));
        match value {
            Some(Value::String(message)) => message.clone(),
            Some(value) => value
                .get("message")
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .unwrap_or_else(|| value.to_string()),
            None => "Gladia error".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transcript_event_decodes() {
        let event = decode_event(
            r#"{"type":"transcript","data":{"is_final":true,"utterance":{"text":"hello","language":"en"}}}"#,
        )
        .expect("decodes");
        assert_eq!(event.event_type, "transcript");
        assert_eq!(event.transcript(), Some(("hello".to_string(), true)));
    }

    #[test]
    fn translation_event_decodes() {
        let event = decode_event(
            r#"{"type":"translation","data":{"translated_utterance":{"text":"hola"},"original_language":"en","target_language":"es"}}"#,
        )
        .expect("decodes");
        assert_eq!(event.translation().as_deref(), Some("hola"));
    }

    #[test]
    fn error_event_summarizes() {
        let event =
            decode_event(r#"{"type":"error","error":{"message":"bad key"}}"#).expect("decodes");
        assert_eq!(event.error_summary(), "bad key");
    }
}
