//! Wire protocol types for the Azure Voice Live Realtime API.

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};
use crate::providers::azure::config::AzureConfig;

/// JSON codec for Azure Voice Live client commands and server events.
#[derive(Default, Clone)]
pub struct AzureProtocol;

impl Protocol for AzureProtocol {
    type Command = AzureCommand;
    type Event = AzureServerEvent;

    const ENDPOINT: &'static str = "/voice-live/realtime";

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

/// Client → server Azure Voice Live JSON messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum AzureCommand {
    /// Configure the session.
    SessionUpdate(SessionUpdateCommand),
    /// Append base64 PCM16 audio to the input buffer.
    InputAudio(InputAudioCommand),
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
    pub fn from_config(config: &AzureConfig) -> Self {
        Self {
            event_type: "session.update",
            session: SessionConfig {
                instructions: config.effective_instructions(),
                voice: VoiceConfig {
                    name: config.voice.clone(),
                    voice_type: "azure-standard",
                },
                input_audio_sampling_rate: 24_000,
                input_audio_transcription: TranscriptionConfig {
                    model: "gpt-live-transcribe",
                    language: config.source_language.clone(),
                },
                turn_detection: TurnDetection {
                    detection_type: "azure_semantic_vad",
                    silence_duration_ms: 500,
                },
            },
        }
    }
}

/// `input_audio_buffer.append` command payload.
#[derive(Debug, Serialize)]
pub struct InputAudioCommand {
    #[serde(rename = "type")]
    event_type: &'static str,
    #[serde(serialize_with = "serialize_bytes_as_str")]
    audio: Bytes,
}

impl InputAudioCommand {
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
    voice: VoiceConfig,
    input_audio_sampling_rate: u32,
    input_audio_transcription: TranscriptionConfig,
    turn_detection: TurnDetection,
}

#[derive(Debug, Serialize)]
struct VoiceConfig {
    name: String,
    #[serde(rename = "type")]
    voice_type: &'static str,
}

#[derive(Debug, Serialize)]
struct TranscriptionConfig {
    model: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
}

#[derive(Debug, Serialize)]
struct TurnDetection {
    #[serde(rename = "type")]
    detection_type: &'static str,
    silence_duration_ms: u32,
}

/// Server → client Azure Voice Live event.
#[derive(Debug, Deserialize)]
pub struct AzureServerEvent {
    /// Event type string (for example `response.output_audio.delta`).
    #[serde(rename = "type")]
    pub event_type: String,
    /// Incremental audio or transcript delta when applicable.
    #[serde(default)]
    pub delta: Option<String>,
    /// Complete transcript or text payload when applicable.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Text payload from output text events.
    #[serde(default)]
    pub text: Option<String>,
    /// Error payload for `type == "error"`.
    #[serde(default)]
    pub error: Option<AzureErrorPayload>,
}

/// Error payload from Voice Live (object or plain string).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum AzureErrorPayload {
    /// Structured error object.
    Object(AzureError),
    /// Plain error message.
    Message(String),
}

/// Structured Azure error object.
#[derive(Debug, Deserialize)]
pub struct AzureError {
    /// Human-readable error message.
    #[serde(default)]
    pub message: Option<String>,
    /// Error type/code string.
    #[serde(default, rename = "type")]
    pub error_type: Option<String>,
    /// Optional numeric or string code.
    #[serde(default)]
    pub code: Option<serde_json::Value>,
}

impl AzureErrorPayload {
    /// Format the error for display.
    pub fn summary(&self) -> String {
        match self {
            Self::Message(message) => message.clone(),
            Self::Object(error) => {
                let message = error.message.as_deref().unwrap_or("no message");
                let kind = error.error_type.as_deref().unwrap_or("error");
                format!("{kind}: {message}")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_update_contains_audio_and_interpreter_settings() {
        let mut cfg = AzureConfig::default();
        cfg.with_target_language("en")
            .with_source_language("ru")
            .with_voice("ru-RU-SvetlanaNeural");

        let command = AzureCommand::SessionUpdate(SessionUpdateCommand::from_config(&cfg));
        let json = serde_json::to_value(&command).expect("session.update serializes");

        assert_eq!(json["type"], "session.update");
        assert_eq!(json["session"]["voice"]["name"], "ru-RU-SvetlanaNeural");
        assert_eq!(json["session"]["voice"]["type"], "azure-standard");
        assert_eq!(json["session"]["input_audio_sampling_rate"], 24_000);
        assert_eq!(
            json["session"]["input_audio_transcription"]["model"],
            "gpt-live-transcribe"
        );
        assert_eq!(
            json["session"]["input_audio_transcription"]["language"],
            "ru"
        );
        assert_eq!(
            json["session"]["turn_detection"]["type"],
            "azure_semantic_vad"
        );
        assert!(
            json["session"]["instructions"]
                .as_str()
                .expect("instructions string")
                .contains("into en")
        );
    }

    #[test]
    fn input_audio_command_serializes_base64() {
        let command = AzureCommand::InputAudio(InputAudioCommand::new(Bytes::from_static(b"AAAA")));
        let json = serde_json::to_value(&command).expect("append serializes");
        assert_eq!(json["type"], "input_audio_buffer.append");
        assert_eq!(json["audio"], "AAAA");
    }

    #[test]
    fn server_events_decode_audio_and_transcript() {
        let audio: AzureServerEvent =
            serde_json::from_str(r#"{"type":"response.output_audio.delta","delta":"AAAA"}"#)
                .expect("audio event decodes");
        assert_eq!(audio.delta.as_deref(), Some("AAAA"));

        let transcript: AzureServerEvent = serde_json::from_str(
            r#"{"type":"conversation.item.input_audio_transcription.completed","transcript":"hello"}"#,
        )
        .expect("transcript event decodes");
        assert_eq!(transcript.transcript.as_deref(), Some("hello"));
    }

    #[test]
    fn error_event_decodes_and_summarizes() {
        let event: AzureServerEvent = serde_json::from_str(
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"bad model"}}"#,
        )
        .expect("error event decodes");
        let error = event.error.expect("error payload");
        assert_eq!(error.summary(), "invalid_request_error: bad model");
    }
}
