//! Wire protocol types for ElevenLabs Realtime Translation.

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};

/// JSON codec for ElevenLabs realtime translation messages.
#[derive(Default, Clone)]
pub struct ElevenLabsProtocol;

impl Protocol for ElevenLabsProtocol {
    type Command = ElevenLabsCommand;
    type Event = ElevenLabsEvent;

    const ENDPOINT: &'static str = "/v1/translation/realtime";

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

/// Client → server ElevenLabs messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum ElevenLabsCommand {
    /// Send a base64 PCM audio chunk.
    InputAudio(InputAudioChunk),
    /// Signal that no more audio will be sent.
    EndOfStream(EndOfStreamCommand),
}

/// `input_audio_chunk` message.
#[derive(Debug, Serialize)]
pub struct InputAudioChunk {
    message_type: &'static str,
    #[serde(serialize_with = "serialize_bytes_as_str")]
    audio_base_64: Bytes,
}

impl InputAudioChunk {
    /// Build an `input_audio_chunk` message from base64 PCM bytes.
    pub fn new(base64_audio: Bytes) -> Self {
        Self {
            message_type: "input_audio_chunk",
            audio_base_64: base64_audio,
        }
    }
}

/// `end_of_stream` message.
#[derive(Debug, Serialize)]
pub struct EndOfStreamCommand {
    message_type: &'static str,
}

impl EndOfStreamCommand {
    /// Build an `end_of_stream` message.
    pub fn new() -> Self {
        Self {
            message_type: "end_of_stream",
        }
    }
}

impl Default for EndOfStreamCommand {
    fn default() -> Self {
        Self::new()
    }
}

/// Server → client ElevenLabs event.
#[derive(Debug, Deserialize)]
pub struct ElevenLabsEvent {
    /// Message type discriminator.
    #[serde(rename = "message_type")]
    pub message_type: String,
    /// Transcript or translation text when applicable.
    #[serde(default)]
    pub text: Option<String>,
    /// Base64 audio data for `audio` events.
    #[serde(default)]
    pub data: Option<String>,
    /// Sample rate reported with `audio` events.
    #[serde(default)]
    pub sample_rate: Option<u32>,
    /// Session identifier for `session_started`.
    #[serde(default)]
    pub session_id: Option<String>,
    /// Status string for `status` events.
    #[serde(default)]
    pub status: Option<String>,
    /// Error message for `error` events.
    #[serde(default)]
    pub error: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_audio_chunk_serializes_base64() {
        let command =
            ElevenLabsCommand::InputAudio(InputAudioChunk::new(Bytes::from_static(b"AAAA")));
        let json = serde_json::to_value(&command).expect("chunk serializes");
        assert_eq!(json["message_type"], "input_audio_chunk");
        assert_eq!(json["audio_base_64"], "AAAA");
    }

    #[test]
    fn end_of_stream_serializes() {
        let command = ElevenLabsCommand::EndOfStream(EndOfStreamCommand::new());
        let json = serde_json::to_value(&command).expect("end serializes");
        assert_eq!(json["message_type"], "end_of_stream");
    }

    #[test]
    fn audio_and_error_events_decode() {
        let audio: ElevenLabsEvent =
            serde_json::from_str(r#"{"message_type":"audio","data":"AAAA","sample_rate":24000}"#)
                .expect("audio decodes");
        assert_eq!(audio.data.as_deref(), Some("AAAA"));
        assert_eq!(audio.sample_rate, Some(24_000));

        let error: ElevenLabsEvent =
            serde_json::from_str(r#"{"message_type":"error","error":"bad audio"}"#)
                .expect("error decodes");
        assert_eq!(error.error.as_deref(), Some("bad audio"));
    }

    #[test]
    fn transcript_and_translation_decode() {
        let partial: ElevenLabsEvent =
            serde_json::from_str(r#"{"message_type":"partial_transcript","text":"hello"}"#)
                .expect("partial decodes");
        assert_eq!(partial.text.as_deref(), Some("hello"));

        let translation: ElevenLabsEvent =
            serde_json::from_str(r#"{"message_type":"translation","text":"hola"}"#)
                .expect("translation decodes");
        assert_eq!(translation.text.as_deref(), Some("hola"));
    }
}
