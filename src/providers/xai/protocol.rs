//! Wire protocol types for the xAI Grok Voice Realtime API.

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};
use crate::providers::xai::config::XaiConfig;

/// JSON codec for Grok Realtime client commands and server events.
#[derive(Default, Clone)]
pub struct XaiProtocol;

impl Protocol for XaiProtocol {
    type Command = XaiCommand;
    type Event = XaiServerEvent;

    const ENDPOINT: &'static str = "/v1/realtime";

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

/// Client → server Grok Realtime JSON messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum XaiCommand {
    /// Configure the session (instructions, voice, audio formats, VAD).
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
    pub fn from_config(config: &XaiConfig) -> Self {
        Self {
            event_type: "session.update",
            session: SessionConfig {
                voice: config.voice.clone(),
                instructions: config.effective_instructions(),
                turn_detection: TurnDetection {
                    detection_type: "server_vad",
                },
                audio: SessionAudio {
                    input: AudioInput {
                        format: AudioFormat {
                            format_type: "audio/pcm",
                            rate: 24_000,
                        },
                        transcription: Some(TranscriptionConfig {
                            model: "grok-transcribe",
                            language_hint: config.source_language.clone(),
                        }),
                    },
                    output: AudioOutput {
                        format: AudioFormat {
                            format_type: "audio/pcm",
                            rate: 24_000,
                        },
                    },
                },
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
    voice: String,
    instructions: String,
    turn_detection: TurnDetection,
    audio: SessionAudio,
}

#[derive(Debug, Serialize)]
struct TurnDetection {
    #[serde(rename = "type")]
    detection_type: &'static str,
}

#[derive(Debug, Serialize)]
struct SessionAudio {
    input: AudioInput,
    output: AudioOutput,
}

#[derive(Debug, Serialize)]
struct AudioInput {
    format: AudioFormat,
    #[serde(skip_serializing_if = "Option::is_none")]
    transcription: Option<TranscriptionConfig>,
}

#[derive(Debug, Serialize)]
struct AudioFormat {
    #[serde(rename = "type")]
    format_type: &'static str,
    rate: u32,
}

#[derive(Debug, Serialize)]
struct TranscriptionConfig {
    model: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_hint: Option<String>,
}

#[derive(Debug, Serialize)]
struct AudioOutput {
    format: AudioFormat,
}

/// Server → client Grok Realtime event.
#[derive(Debug, Deserialize)]
pub struct XaiServerEvent {
    /// Event type string (for example `response.output_audio.delta`).
    #[serde(rename = "type")]
    pub event_type: String,
    /// Incremental audio or transcript delta when applicable.
    #[serde(default)]
    pub delta: Option<String>,
    /// Cumulative transcript for `...transcription.updated` events.
    #[serde(default)]
    pub transcript: Option<String>,
    /// Audio payload field used by some events.
    #[serde(default)]
    pub audio: Option<String>,
    /// Error payload when `type == "error"`.
    #[serde(default)]
    pub error: Option<XaiError>,
}

/// Error payload from Grok Realtime.
#[derive(Debug, Deserialize)]
pub struct XaiError {
    /// Human-readable error message.
    #[serde(default)]
    pub message: Option<String>,
    /// Error code or type.
    #[serde(default, rename = "type")]
    pub error_type: Option<String>,
    /// Optional error code.
    #[serde(default)]
    pub code: Option<serde_json::Value>,
}

impl XaiError {
    /// Format the error for display.
    pub fn summary(&self) -> String {
        let message = self.message.as_deref().unwrap_or("no message");
        let kind = self.error_type.as_deref().unwrap_or("error");
        format!("{kind}: {message}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_update_contains_audio_and_interpreter_settings() {
        let mut cfg = XaiConfig::default();
        cfg.with_source_language("ru")
            .with_target_language("en")
            .with_voice("eve");

        let command = XaiCommand::SessionUpdate(SessionUpdateCommand::from_config(&cfg));
        let json = serde_json::to_value(&command).expect("session.update serializes");

        assert_eq!(json["type"], "session.update");
        assert_eq!(json["session"]["voice"], "eve");
        assert_eq!(json["session"]["turn_detection"]["type"], "server_vad");
        assert_eq!(
            json["session"]["audio"]["input"]["format"]["type"],
            "audio/pcm"
        );
        assert_eq!(json["session"]["audio"]["input"]["format"]["rate"], 24_000);
        assert_eq!(
            json["session"]["audio"]["input"]["transcription"]["model"],
            "grok-transcribe"
        );
        assert_eq!(
            json["session"]["audio"]["input"]["transcription"]["language_hint"],
            "ru"
        );
        assert_eq!(json["session"]["audio"]["output"]["format"]["rate"], 24_000);
        assert!(
            json["session"]["instructions"]
                .as_str()
                .expect("instructions string")
                .contains("into en")
        );
    }

    #[test]
    fn input_audio_append_serializes_base64() {
        let command = XaiCommand::InputAudio(InputAudioAppend::new(Bytes::from_static(b"AAAA")));
        let json = serde_json::to_value(&command).expect("append serializes");
        assert_eq!(json["type"], "input_audio_buffer.append");
        assert_eq!(json["audio"], "AAAA");
    }

    #[test]
    fn server_events_decode_audio_and_transcript() {
        let audio: XaiServerEvent =
            serde_json::from_str(r#"{"type":"response.output_audio.delta","delta":"AAAA"}"#)
                .expect("audio event decodes");
        assert_eq!(audio.event_type, "response.output_audio.delta");
        assert_eq!(audio.delta.as_deref(), Some("AAAA"));

        let transcript: XaiServerEvent = serde_json::from_str(
            r#"{"type":"conversation.item.input_audio_transcription.updated","transcript":"hello"}"#,
        )
        .expect("transcript event decodes");
        assert_eq!(transcript.transcript.as_deref(), Some("hello"));
    }

    #[test]
    fn error_event_decodes_and_summarizes() {
        let event: XaiServerEvent = serde_json::from_str(
            r#"{"type":"error","error":{"type":"invalid_request_error","message":"bad model"}}"#,
        )
        .expect("error event decodes");
        let error = event.error.expect("error payload");
        assert_eq!(error.summary(), "invalid_request_error: bad model");
    }
}
