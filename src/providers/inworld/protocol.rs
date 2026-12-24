//! Wire protocol types for the Inworld Realtime API.

use bytes::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};
use crate::providers::inworld::config::InworldConfig;

/// JSON codec for Inworld Realtime client commands and server events.
#[derive(Default, Clone)]
pub struct InworldProtocol;

impl Protocol for InworldProtocol {
    type Command = InworldCommand;
    type Event = InworldServerEvent;

    const ENDPOINT: &'static str = "/api/v1/realtime/session";

    fn encode(&self, command: &Self::Command) -> Result<TransportData> {
        let json = serde_json::to_string(command).map_err(ProtocolError::Json)?;
        Ok(TransportData::Text(json.into()))
    }

    fn decode(&self, data: TransportData) -> Result<Self::Event> {
        match data {
            TransportData::Text(text) => {
                let s = std::str::from_utf8(text.as_ref())
                    .map_err(|e| ProtocolError::Other(e.to_string()))?;
                Ok(serde_json::from_str(s).map_err(|e| {
                    ProtocolError::Other(format!(
                        "{}: {}",
                        e,
                        s.chars().take(300).collect::<String>()
                    ))
                })?)
            }
            TransportData::Binary(_) => Err(ProtocolError::UnexpectedBinaryData.into()),
        }
    }
}

/// Client → server Inworld Realtime messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum InworldCommand {
    /// Configure the session.
    SessionUpdate(SessionUpdateCommand),
    /// Append base64 PCM16 audio to the input buffer.
    InputAudio(InputAudioAppend),
}

/// `session.update` command payload.
#[derive(Debug, Serialize)]
pub struct SessionUpdateCommand {
    #[serde(rename = "type")]
    event_type: &'static str,
    session: SessionConfig,
}

impl SessionUpdateCommand {
    /// Build an interpreter session configuration from a provider config.
    pub fn from_config(config: &InworldConfig) -> Self {
        Self {
            event_type: "session.update",
            session: SessionConfig {
                instructions: config.effective_instructions(),
            },
        }
    }
}

/// `input_audio_buffer.append` command payload.
#[derive(Debug, Serialize)]
pub struct InputAudioAppend {
    #[serde(rename = "type")]
    event_type: &'static str,
    #[serde(serialize_with = "serialize_bytes_as_str")]
    audio: Bytes,
}

impl InputAudioAppend {
    /// Build an append command from base64-encoded PCM16 bytes.
    pub fn new(base64_audio: Bytes) -> Self {
        Self {
            event_type: "input_audio_buffer.append",
            audio: base64_audio,
        }
    }
}

#[derive(Debug, Serialize)]
struct SessionConfig {
    instructions: String,
}

/// Server → client Inworld Realtime event.
#[derive(Debug, Deserialize, Default)]
pub struct InworldServerEvent {
    /// Event type string.
    #[serde(rename = "type", default)]
    pub event_type: String,
    /// Incremental audio/transcript delta.
    #[serde(default)]
    pub delta: Option<String>,
    /// Complete transcript.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Complete text.
    #[serde(default)]
    pub text: Option<String>,
    /// Error payload.
    #[serde(default)]
    pub error: Option<Value>,
}

impl InworldServerEvent {
    /// Format an error payload for display.
    pub fn error_summary(&self) -> String {
        match &self.error {
            Some(Value::String(message)) => message.clone(),
            Some(value) => value
                .get("message")
                .and_then(Value::as_str)
                .map(ToString::to_string)
                .unwrap_or_else(|| value.to_string()),
            None => "Inworld error".to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_update_contains_interpreter_prompt() {
        let mut cfg = InworldConfig::default();
        cfg.with_target_language("de");
        let command = InworldCommand::SessionUpdate(SessionUpdateCommand::from_config(&cfg));
        let json = serde_json::to_value(&command).expect("session.update serializes");
        assert_eq!(json["type"], "session.update");
        assert!(
            json["session"]["instructions"]
                .as_str()
                .expect("instructions string")
                .contains("into de")
        );
    }

    #[test]
    fn input_audio_append_serializes_base64() {
        let command =
            InworldCommand::InputAudio(InputAudioAppend::new(Bytes::from_static(b"AAAA")));
        let json = serde_json::to_value(&command).expect("append serializes");
        assert_eq!(json["type"], "input_audio_buffer.append");
        assert_eq!(json["audio"], "AAAA");
    }

    #[test]
    fn events_decode() {
        let audio: InworldServerEvent =
            serde_json::from_str(r#"{"type":"response.output_audio.delta","delta":"AAAA"}"#)
                .expect("audio decodes");
        assert_eq!(audio.delta.as_deref(), Some("AAAA"));

        let error: InworldServerEvent =
            serde_json::from_str(r#"{"type":"error","error":{"message":"bad key"}}"#)
                .expect("error decodes");
        assert_eq!(error.error_summary(), "bad key");
    }
}
