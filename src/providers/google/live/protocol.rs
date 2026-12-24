//! Wire protocol types for the Gemini Live `BidiGenerateContent` API.

use bytes::Bytes;
use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::core::protocol::Protocol;
use crate::core::transport::{TransportData, serialize_bytes_as_str};

/// MIME type of the raw 16 kHz PCM16 input stream.
pub const INPUT_MIME_TYPE: &str = "audio/pcm;rate=16000";

/// JSON codec for Gemini Live client commands and server messages.
#[derive(Default, Clone)]
pub struct GeminiProtocol;

impl Protocol for GeminiProtocol {
    type Command = GeminiCommand;
    type Event = GeminiServerMessage;

    const ENDPOINT: &'static str =
        "/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent";

    fn encode(&self, command: &Self::Command) -> Result<TransportData> {
        let json = serde_json::to_string(command).map_err(ProtocolError::Json)?;
        Ok(TransportData::Text(json.into()))
    }

    fn decode(&self, data: TransportData) -> Result<Self::Event> {
        match data {
            TransportData::Text(text) => {
                let s = std::str::from_utf8(text.as_ref())
                    .map_err(|e| ProtocolError::Other(e.to_string()))?;
                Ok(serde_json::from_str(s)
                    .map_err(|e| ProtocolError::Other(format!("{}: {}", e, brief_frame(s))))?)
            }
            TransportData::Binary(_) => Err(ProtocolError::UnexpectedBinaryData.into()),
        }
    }
}

/// Client → server Gemini Live JSON messages.
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum GeminiCommand {
    /// Initial session setup.
    Setup(SetupCommand),
    /// Real-time audio chunk.
    RealtimeAudio(RealtimeAudioCommand),
    /// End-of-audio marker for the current stream.
    AudioStreamEnd(AudioStreamEndCommand),
}

/// The first message sent after connecting: `{ "setup": ... }`.
#[derive(Debug, Serialize)]
pub struct SetupCommand {
    /// Session setup payload.
    pub setup: Setup,
}

impl SetupCommand {
    /// Build a Live Translate setup message from the provider config.
    pub fn from_config(config: &crate::providers::google::live::GeminiLiveConfig) -> Self {
        let speech_config = config.voice_name.as_ref().map(|voice| SpeechConfig {
            voice_config: VoiceConfig {
                prebuilt_voice_config: PrebuiltVoiceConfig {
                    voice_name: voice.clone(),
                },
            },
        });

        Self {
            setup: Setup {
                model: config.model_resource(),
                input_audio_transcription: AudioTranscriptionConfig {},
                output_audio_transcription: AudioTranscriptionConfig {},
                generation_config: GenerationConfig {
                    response_modalities: vec!["AUDIO".to_string()],
                    translation_config: TranslationConfig {
                        target_language_code: config.target_language.clone(),
                        echo_target_language: config.echo_target_language,
                    },
                    speech_config,
                },
                system_instruction: config.system_instruction.as_ref().map(|text| {
                    SystemInstruction {
                        parts: vec![TextPart { text: text.clone() }],
                    }
                }),
            },
        }
    }
}

/// Setup fields for `BidiGenerateContent`.
#[derive(Debug, Serialize)]
pub struct Setup {
    /// Model resource, for example `models/gemini-4-live-translate`.
    pub model: String,
    /// Enables source-audio transcriptions.
    #[serde(rename = "inputAudioTranscription")]
    pub input_audio_transcription: AudioTranscriptionConfig,
    /// Enables translated-audio transcriptions.
    #[serde(rename = "outputAudioTranscription")]
    pub output_audio_transcription: AudioTranscriptionConfig,
    /// Generation and translation settings.
    #[serde(rename = "generationConfig")]
    pub generation_config: GenerationConfig,
    /// Optional translation instructions/glossary.
    #[serde(rename = "systemInstruction", skip_serializing_if = "Option::is_none")]
    pub system_instruction: Option<SystemInstruction>,
}

/// Empty object that enables transcription for an audio direction.
#[derive(Debug, Serialize)]
pub struct AudioTranscriptionConfig {}

/// Generation settings for Live Translate.
#[derive(Debug, Serialize)]
pub struct GenerationConfig {
    /// Output modalities; Live Translate uses `["AUDIO"]`.
    #[serde(rename = "responseModalities")]
    pub response_modalities: Vec<String>,
    /// Translation target configuration.
    #[serde(rename = "translationConfig")]
    pub translation_config: TranslationConfig,
    /// Optional preset voice configuration.
    #[serde(rename = "speechConfig", skip_serializing_if = "Option::is_none")]
    pub speech_config: Option<SpeechConfig>,
}

/// Live Translate target-language settings.
#[derive(Debug, Serialize)]
pub struct TranslationConfig {
    /// Target BCP-47 language code.
    #[serde(rename = "targetLanguageCode")]
    pub target_language_code: String,
    /// Echo audio already in the target language.
    #[serde(rename = "echoTargetLanguage")]
    pub echo_target_language: bool,
}

/// Voice selection for translated audio.
#[derive(Debug, Serialize)]
pub struct SpeechConfig {
    /// Voice configuration.
    #[serde(rename = "voiceConfig")]
    pub voice_config: VoiceConfig,
}

/// Voice config wrapper.
#[derive(Debug, Serialize)]
pub struct VoiceConfig {
    /// Prebuilt voice selection.
    #[serde(rename = "prebuiltVoiceConfig")]
    pub prebuilt_voice_config: PrebuiltVoiceConfig,
}

/// Name of a preset voice.
#[derive(Debug, Serialize)]
pub struct PrebuiltVoiceConfig {
    /// Preset voice name.
    #[serde(rename = "voiceName")]
    pub voice_name: String,
}

/// Optional system instruction for translation context.
#[derive(Debug, Serialize)]
pub struct SystemInstruction {
    /// Instruction parts.
    pub parts: Vec<TextPart>,
}

/// A text part of a system instruction.
#[derive(Debug, Serialize)]
pub struct TextPart {
    /// Instruction text.
    pub text: String,
}

/// Real-time audio input message: `{ "realtimeInput": { "audio": ... } }`.
#[derive(Debug, Serialize)]
pub struct RealtimeAudioCommand {
    /// Real-time input payload.
    #[serde(rename = "realtimeInput")]
    pub realtime_input: RealtimeAudioInput,
}

/// Real-time input carrying one audio blob.
#[derive(Debug, Serialize)]
pub struct RealtimeAudioInput {
    /// Base64-encoded PCM audio.
    pub audio: AudioBlob,
}

/// Base64 PCM audio blob with its MIME type.
#[derive(Debug, Serialize)]
pub struct AudioBlob {
    /// Base64-encoded audio bytes.
    #[serde(serialize_with = "serialize_bytes_as_str")]
    pub data: Bytes,
    /// MIME type including the sample rate (`audio/pcm;rate=16000`).
    #[serde(rename = "mimeType")]
    pub mime_type: String,
}

/// End-of-audio marker: `{ "realtimeInput": { "audioStreamEnd": true } }`.
#[derive(Debug, Serialize)]
pub struct AudioStreamEndCommand {
    /// End marker payload.
    #[serde(rename = "realtimeInput")]
    pub realtime_input: RealtimeAudioStreamEnd,
}

/// Realtime input end marker.
#[derive(Debug, Serialize)]
pub struct RealtimeAudioStreamEnd {
    /// Signal that the current audio stream ended.
    #[serde(rename = "audioStreamEnd")]
    pub audio_stream_end: bool,
}

/// Server → client Gemini Live message.
#[derive(Debug, Deserialize, Default)]
pub struct GeminiServerMessage {
    /// Present on the acknowledgement to `setup`.
    #[serde(rename = "setupComplete", default)]
    pub setup_complete: Option<SetupComplete>,
    /// Content generated by the model or transcripts.
    #[serde(rename = "serverContent", default)]
    pub server_content: Option<ServerContent>,
    /// Server asks the client to reconnect/go away.
    #[serde(rename = "goAway", default)]
    pub go_away: Option<GoAway>,
    /// API error payload.
    #[serde(default)]
    pub error: Option<GeminiError>,
}

/// Acknowledgement that setup was accepted.
#[derive(Debug, Deserialize, Default)]
pub struct SetupComplete {}

/// Server go-away notice.
#[derive(Debug, Deserialize)]
pub struct GoAway {
    /// Time left before the server closes the session, if provided.
    #[serde(rename = "timeLeft", default)]
    pub time_left: Option<String>,
}

/// Gemini API error payload.
#[derive(Debug, Deserialize)]
pub struct GeminiError {
    /// Numeric error code.
    #[serde(default)]
    pub code: Option<i32>,
    /// Human-readable error message.
    #[serde(default)]
    pub message: Option<String>,
    /// Canonical status, for example `INVALID_ARGUMENT`.
    #[serde(default)]
    pub status: Option<String>,
}

impl GeminiError {
    /// Format the error for display.
    pub fn summary(&self) -> String {
        let status = self
            .status
            .as_deref()
            .map(|s| format!(" [{s}]"))
            .unwrap_or_default();
        let message = self.message.as_deref().unwrap_or("no message");
        match self.code {
            Some(code) => format!("{message}{status} (code {code})"),
            None => format!("{message}{status}"),
        }
    }
}

/// Content included in a server message.
#[derive(Debug, Deserialize, Default)]
pub struct ServerContent {
    /// Source-audio transcription.
    #[serde(rename = "inputTranscription", default)]
    pub input_transcription: Option<Transcription>,
    /// Translated-audio transcription.
    #[serde(rename = "outputTranscription", default)]
    pub output_transcription: Option<Transcription>,
    /// Model audio/text output.
    #[serde(rename = "modelTurn", default)]
    pub model_turn: Option<ModelTurn>,
    /// A turn finished.
    #[serde(rename = "turnComplete", default)]
    pub turn_complete: bool,
    /// The model output was interrupted.
    #[serde(default)]
    pub interrupted: bool,
    /// Generation completed.
    #[serde(rename = "generationComplete", default)]
    pub generation_complete: bool,
}

/// Incremental transcription chunk.
#[derive(Debug, Deserialize)]
pub struct Transcription {
    /// Text delta or full text depending on the server event.
    #[serde(default)]
    pub text: Option<String>,
    /// BCP-47 language code when reported.
    #[serde(rename = "languageCode", default)]
    pub language_code: Option<String>,
    /// Whether this transcription segment is complete.
    #[serde(default)]
    pub finished: bool,
}

/// Model turn containing output parts.
#[derive(Debug, Deserialize, Default)]
pub struct ModelTurn {
    /// Output parts (audio blobs or text).
    #[serde(default)]
    pub parts: Vec<ContentPart>,
}

/// One part of a model turn.
#[derive(Debug, Deserialize)]
pub struct ContentPart {
    /// Inline base64 audio data.
    #[serde(rename = "inlineData", default)]
    pub inline_data: Option<InlineData>,
    /// Optional text payload.
    #[serde(default)]
    pub text: Option<String>,
}

/// Inline audio payload.
#[derive(Debug, Deserialize)]
pub struct InlineData {
    /// Base64-encoded audio bytes.
    #[serde(default)]
    pub data: Option<String>,
    /// MIME type of the inline data.
    #[serde(rename = "mimeType", default)]
    pub mime_type: Option<String>,
}

fn brief_frame(text: &str) -> String {
    const LIMIT: usize = 300;
    let mut out: String = text.chars().take(LIMIT).collect();
    if text.chars().count() > LIMIT {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::providers::google::live::GeminiLiveConfig;

    #[test]
    fn setup_message_contains_translation_config() {
        let mut cfg = GeminiLiveConfig::default();
        cfg.with_target_language("pl")
            .with_echo_target_language(true)
            .with_system_instruction("Use formal Polish.");

        let command = GeminiCommand::Setup(SetupCommand::from_config(&cfg));
        let json = serde_json::to_value(&command).expect("setup serializes");

        let setup = &json["setup"];
        assert_eq!(setup["model"], "models/gemini-4-live-translate");
        assert_eq!(setup["generationConfig"]["responseModalities"][0], "AUDIO");
        assert_eq!(
            setup["generationConfig"]["translationConfig"]["targetLanguageCode"],
            "pl"
        );
        assert_eq!(
            setup["generationConfig"]["translationConfig"]["echoTargetLanguage"],
            true
        );
        assert_eq!(setup["inputAudioTranscription"], serde_json::json!({}));
        assert_eq!(setup["outputAudioTranscription"], serde_json::json!({}));
        assert_eq!(
            setup["systemInstruction"]["parts"][0]["text"],
            "Use formal Polish."
        );
    }

    #[test]
    fn audio_message_uses_pcm_16k_mime_type() {
        let command = GeminiCommand::RealtimeAudio(RealtimeAudioCommand {
            realtime_input: RealtimeAudioInput {
                audio: AudioBlob {
                    data: Bytes::from_static(b"AAAA"),
                    mime_type: INPUT_MIME_TYPE.to_string(),
                },
            },
        });

        let json = serde_json::to_value(&command).expect("audio serializes");
        assert_eq!(
            json["realtimeInput"]["audio"]["mimeType"],
            "audio/pcm;rate=16000"
        );
        assert_eq!(json["realtimeInput"]["audio"]["data"], "AAAA");
    }

    #[test]
    fn server_message_decodes_transcripts_and_audio() {
        let raw = r#"{
            "setupComplete": {},
            "serverContent": {
                "inputTranscription": {"text": "hello", "languageCode": "en"},
                "outputTranscription": {"text": "hola", "languageCode": "es"},
                "modelTurn": {"parts": [{"inlineData": {"data": "AAAA", "mimeType": "audio/pcm;rate=24000"}}]},
                "turnComplete": true
            }
        }"#;

        let message: GeminiServerMessage = serde_json::from_str(raw).expect("server event decodes");
        assert!(message.setup_complete.is_some());

        let content = message.server_content.expect("serverContent present");
        assert_eq!(
            content.input_transcription.and_then(|t| t.text).as_deref(),
            Some("hello")
        );
        assert_eq!(
            content.output_transcription.and_then(|t| t.text).as_deref(),
            Some("hola")
        );
        assert!(content.turn_complete);
        let part = &content.model_turn.expect("modelTurn").parts[0];
        assert_eq!(
            part.inline_data.as_ref().and_then(|d| d.data.as_deref()),
            Some("AAAA")
        );
    }

    #[test]
    fn error_message_decodes_and_summarizes() {
        let raw = r#"{"error":{"code":400,"message":"Invalid value","status":"INVALID_ARGUMENT"}}"#;
        let message: GeminiServerMessage = serde_json::from_str(raw).expect("error decodes");
        let error = message.error.expect("error payload");
        assert_eq!(
            error.summary(),
            "Invalid value [INVALID_ARGUMENT] (code 400)"
        );
    }
}
