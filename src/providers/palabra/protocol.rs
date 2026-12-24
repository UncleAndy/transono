//! Wire protocol types for the Palabra speech-to-speech WebSocket API.

use bytes::Bytes;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};
use crate::providers::palabra::config::PalabraConfig;

/// JSON codec for Palabra streaming API messages.
#[derive(Default, Clone)]
pub struct PalabraProtocol;

impl Protocol for PalabraProtocol {
    type Command = PalabraCommand;
    type Event = PalabraEvent;

    const ENDPOINT: &'static str = "/streaming-api";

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

/// Client → server Palabra JSON messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum PalabraCommand {
    /// Create or update the translation task.
    SetTask(SetTaskCommand),
    /// Send one base64-encoded audio chunk.
    InputAudio(InputAudioCommand),
    /// Finish the task and ask the server to flush pending audio.
    EndTask(EndTaskCommand),
}

/// `set_task` command payload.
#[derive(Debug, Serialize)]
pub struct SetTaskCommand {
    message_type: &'static str,
    data: SetTaskData,
}

impl SetTaskCommand {
    /// Build a `set_task` command for a speech-to-speech translation session.
    pub fn from_config(config: &PalabraConfig) -> Self {
        Self {
            message_type: "set_task",
            data: SetTaskData {
                input_stream: InputStream {
                    content_type: "audio",
                    source: InputSource {
                        source_type: "ws",
                        format: "pcm_s16le",
                        sample_rate: config.input_sample_rate,
                        channels: 1,
                    },
                },
                output_stream: OutputStream {
                    content_type: "audio",
                    target: OutputTarget {
                        target_type: "ws",
                        format: "pcm_s16le",
                    },
                },
                pipeline: Pipeline {
                    transcription: TranscriptionConfig {
                        source_language: config.source_language.clone(),
                    },
                    translations: vec![TranslationConfig {
                        target_language: config.target_language.clone(),
                        speech_generation: SpeechGeneration {
                            voice_id: config.voice_id.clone(),
                        },
                    }],
                    allowed_message_types: vec![
                        "partial_transcription".to_string(),
                        "partial_translated_transcription".to_string(),
                        "translated_transcription".to_string(),
                        "validated_transcription".to_string(),
                        "turn_changed".to_string(),
                    ],
                },
            },
        }
    }
}

/// `input_audio_data` command payload.
#[derive(Debug, Serialize)]
pub struct InputAudioCommand {
    message_type: &'static str,
    data: InputAudioData,
}

impl InputAudioCommand {
    /// Build an input audio chunk from base64-encoded PCM bytes.
    pub fn new(base64_audio: Bytes) -> Self {
        Self {
            message_type: "input_audio_data",
            data: InputAudioData { data: base64_audio },
        }
    }
}

/// `end_task` command payload.
#[derive(Debug, Serialize)]
pub struct EndTaskCommand {
    message_type: &'static str,
}

impl EndTaskCommand {
    /// Build an `end_task` command.
    pub fn new() -> Self {
        Self {
            message_type: "end_task",
        }
    }
}

impl Default for EndTaskCommand {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Serialize)]
struct SetTaskData {
    input_stream: InputStream,
    output_stream: OutputStream,
    pipeline: Pipeline,
}

#[derive(Debug, Serialize)]
struct InputStream {
    content_type: &'static str,
    source: InputSource,
}

#[derive(Debug, Serialize)]
struct InputSource {
    #[serde(rename = "type")]
    source_type: &'static str,
    format: &'static str,
    sample_rate: u32,
    channels: u32,
}

#[derive(Debug, Serialize)]
struct OutputStream {
    content_type: &'static str,
    target: OutputTarget,
}

#[derive(Debug, Serialize)]
struct OutputTarget {
    #[serde(rename = "type")]
    target_type: &'static str,
    format: &'static str,
}

#[derive(Debug, Serialize)]
struct Pipeline {
    transcription: TranscriptionConfig,
    translations: Vec<TranslationConfig>,
    allowed_message_types: Vec<String>,
}

#[derive(Debug, Serialize)]
struct TranscriptionConfig {
    source_language: String,
}

#[derive(Debug, Serialize)]
struct TranslationConfig {
    target_language: String,
    speech_generation: SpeechGeneration,
}

#[derive(Debug, Serialize)]
struct SpeechGeneration {
    voice_id: String,
}

#[derive(Debug, Serialize)]
struct InputAudioData {
    #[serde(serialize_with = "serialize_bytes_as_str")]
    data: Bytes,
}

/// Server → client Palabra message envelope.
#[derive(Debug, Deserialize)]
pub struct PalabraEvent {
    /// Message type discriminator (for example `output_audio_data`).
    pub message_type: String,
    /// Type-specific payload.
    #[serde(default)]
    pub data: Value,
}

impl PalabraEvent {
    /// Deserialize the `data` payload into a typed value.
    ///
    /// # Errors
    ///
    /// Returns [`crate::core::error::CoreError`] if the payload shape does not
    /// match `T`.
    pub fn parse_data<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_value(self.data.clone()).map_err(|e| ProtocolError::Json(e).into())
    }
}

/// Acknowledgement payload for `set_task`/`pause_task`/`interrupt_task`.
#[derive(Debug, Deserialize)]
pub struct TaskStatusData {
    /// Command being acknowledged.
    #[serde(default)]
    pub command: Option<String>,
    /// Event such as `started` or `updated`.
    #[serde(default)]
    pub event: Option<String>,
    /// Resulting task state, for example `running`.
    #[serde(default)]
    pub task_status: Option<String>,
}

/// Payload of `output_audio_data`.
#[derive(Debug, Deserialize)]
pub struct OutputAudioData {
    /// Base64-encoded TTS audio chunk.
    pub data: String,
    /// TTS language of the chunk.
    #[serde(default)]
    pub language: Option<String>,
    /// Transcription segment id this audio belongs to.
    #[serde(default)]
    pub transcription_id: Option<String>,
    /// True on the last chunk of a phrase.
    #[serde(default)]
    pub last_chunk: bool,
}

/// Payload of transcription events.
#[derive(Debug, Deserialize)]
pub struct TranscriptionEnvelope {
    /// Transcription object.
    pub transcription: TranscriptionData,
}

/// Transcription text and metadata inside Palabra events.
#[derive(Debug, Deserialize)]
pub struct TranscriptionData {
    /// Transcribed text.
    #[serde(default)]
    pub text: Option<String>,
    /// Text language.
    #[serde(default)]
    pub language: Option<String>,
}

/// Error payload returned by Palabra.
#[derive(Debug, Deserialize)]
pub struct PalabraErrorData {
    /// Human-readable message, when present.
    #[serde(default)]
    pub message: Option<String>,
    /// Detailed description, when present.
    #[serde(default)]
    pub desc: Option<String>,
    /// Error code, string or number.
    #[serde(default)]
    pub code: Option<Value>,
}

impl PalabraErrorData {
    /// Format the error for display.
    pub fn summary(&self) -> String {
        let message = self
            .message
            .as_deref()
            .or(self.desc.as_deref())
            .unwrap_or("no message");
        match &self.code {
            Some(code) => format!("{message} (code {code})"),
            None => message.to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_task_contains_streams_and_translation_pipeline() {
        let mut cfg = PalabraConfig::default();
        cfg.with_source_language("en")
            .with_target_language("es")
            .with_input_sample_rate(16_000)
            .with_voice_id("default_high");

        let command = PalabraCommand::SetTask(SetTaskCommand::from_config(&cfg));
        let json = serde_json::to_value(&command).expect("set_task serializes");

        assert_eq!(json["message_type"], "set_task");
        assert_eq!(
            json["data"]["input_stream"]["source"]["sample_rate"],
            16_000
        );
        assert_eq!(
            json["data"]["input_stream"]["source"]["format"],
            "pcm_s16le"
        );
        assert_eq!(
            json["data"]["output_stream"]["target"]["format"],
            "pcm_s16le"
        );
        assert_eq!(
            json["data"]["pipeline"]["transcription"]["source_language"],
            "en"
        );
        assert_eq!(
            json["data"]["pipeline"]["translations"][0]["target_language"],
            "es"
        );
        assert_eq!(
            json["data"]["pipeline"]["translations"][0]["speech_generation"]["voice_id"],
            "default_high"
        );
    }

    #[test]
    fn input_audio_command_serializes_base64() {
        let command =
            PalabraCommand::InputAudio(InputAudioCommand::new(Bytes::from_static(b"AAAA")));
        let json = serde_json::to_value(&command).expect("audio command serializes");
        assert_eq!(json["message_type"], "input_audio_data");
        assert_eq!(json["data"]["data"], "AAAA");
    }

    #[test]
    fn output_audio_event_decodes() {
        let raw = r#"{
            "message_type": "output_audio_data",
            "data": {
                "transcription_id": "t1",
                "language": "es",
                "last_chunk": true,
                "data": "AAAA"
            }
        }"#;
        let event: PalabraEvent = serde_json::from_str(raw).expect("event decodes");
        let data: OutputAudioData = event.parse_data().expect("payload decodes");
        assert_eq!(data.data, "AAAA");
        assert!(data.last_chunk);
        assert_eq!(data.language.as_deref(), Some("es"));
    }

    #[test]
    fn translated_transcription_event_decodes() {
        let raw = r#"{
            "message_type": "translated_transcription",
            "data": {
                "transcription": {
                    "language": "es",
                    "text": "Hola mundo"
                }
            }
        }"#;
        let event: PalabraEvent = serde_json::from_str(raw).expect("event decodes");
        let data: TranscriptionEnvelope = event.parse_data().expect("payload decodes");
        assert_eq!(data.transcription.text.as_deref(), Some("Hola mundo"));
    }

    #[test]
    fn error_payload_summarizes() {
        let data = PalabraErrorData {
            message: None,
            desc: Some("rate limited".to_string()),
            code: Some(Value::String("RATE_LIMIT_EXCEEDED".to_string())),
        };
        assert_eq!(
            data.summary(),
            "rate limited (code \"RATE_LIMIT_EXCEEDED\")"
        );
    }
}
