//! Speechmatics realtime translation JSON payloads and event decoder.

use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::providers::speechmatics::config::SpeechmaticsConfig;

/// Build the `StartRecognition` request JSON.
pub fn start_recognition_request(config: &SpeechmaticsConfig) -> Result<String> {
    let request = StartRecognition {
        message: "StartRecognition",
        audio_format: AudioFormat {
            format_type: "raw",
            encoding: "pcm_s16le",
            sample_rate: config.input_sample_rate,
        },
        transcription_config: TranscriptionConfig {
            model: config.model.clone(),
            language: config.source_language.clone(),
            enable_partials: true,
        },
        translation_config: TranslationConfig {
            target_languages: vec![config.target_language.clone()],
            enable_partials: true,
        },
    };
    serde_json::to_string(&request).map_err(|e| ProtocolError::Json(e).into())
}

/// Build the `EndOfStream` request JSON.
pub fn end_of_stream_request() -> &'static str {
    r#"{"message":"EndOfStream"}"#
}

/// Decode a Speechmatics realtime server message.
pub fn decode_server_message(text: &str) -> Result<SpeechmaticsMessage> {
    serde_json::from_str(text).map_err(|e| {
        ProtocolError::Other(format!(
            "{}: {}",
            e,
            text.chars().take(300).collect::<String>()
        ))
        .into()
    })
}

#[derive(Debug, Serialize)]
struct StartRecognition<'a> {
    message: &'a str,
    audio_format: AudioFormat,
    transcription_config: TranscriptionConfig,
    translation_config: TranslationConfig,
}

#[derive(Debug, Serialize)]
struct AudioFormat {
    #[serde(rename = "type")]
    format_type: &'static str,
    encoding: &'static str,
    sample_rate: u32,
}

#[derive(Debug, Serialize)]
struct TranscriptionConfig {
    model: String,
    language: String,
    enable_partials: bool,
}

#[derive(Debug, Serialize)]
struct TranslationConfig {
    target_languages: Vec<String>,
    enable_partials: bool,
}

/// Server message from Speechmatics realtime API.
#[derive(Debug, Deserialize, Default)]
pub struct SpeechmaticsMessage {
    /// Message name (`RecognitionStarted`, `AddTranslation`, ...).
    #[serde(default)]
    pub message: String,
    /// Translation language code for translation messages.
    #[serde(default)]
    pub language: Option<String>,
    /// Translation sentence results.
    #[serde(default)]
    pub results: Vec<SpeechmaticsResult>,
    /// Error type for `Error` messages.
    #[serde(default)]
    pub reason: Option<String>,
    /// Error details.
    #[serde(default)]
    pub r#type: Option<String>,
}

/// One result item from Speechmatics.
#[derive(Debug, Deserialize)]
pub struct SpeechmaticsResult {
    /// Translated sentence content for translation messages.
    #[serde(default)]
    pub content: Option<String>,
    /// Alternatives for transcript messages.
    #[serde(default)]
    pub alternatives: Vec<SpeechmaticsAlternative>,
}

/// One alternative transcript item.
#[derive(Debug, Deserialize)]
pub struct SpeechmaticsAlternative {
    /// Word/segment text.
    #[serde(default)]
    pub content: String,
}

impl SpeechmaticsMessage {
    /// Assemble transcript text from `AddTranscript`/`AddPartialTranscript`.
    pub fn transcript_text(&self) -> String {
        let words: Vec<&str> = self
            .results
            .iter()
            .filter_map(|result| result.alternatives.first())
            .map(|alternative| alternative.content.as_str())
            .filter(|content| !content.is_empty())
            .collect();
        words.join(" ")
    }

    /// Assemble translated text from `AddTranslation`/`AddPartialTranslation`.
    pub fn translation_text(&self) -> String {
        self.results
            .iter()
            .filter_map(|result| result.content.as_deref())
            .filter(|content| !content.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Format an error message if this is an `Error` response.
    pub fn error_summary(&self) -> Option<String> {
        if self.message != "Error" {
            return None;
        }
        let reason = self.reason.as_deref().unwrap_or("unknown error");
        let kind = self.r#type.as_deref().unwrap_or("Error");
        Some(format!("{kind}: {reason}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_recognition_contains_translation_config() {
        let mut cfg = SpeechmaticsConfig::default();
        cfg.with_source_language("en").with_target_language("de");
        let json: serde_json::Value =
            serde_json::from_str(&start_recognition_request(&cfg).expect("builds")).expect("JSON");
        assert_eq!(json["message"], "StartRecognition");
        assert_eq!(json["audio_format"]["type"], "raw");
        assert_eq!(json["audio_format"]["encoding"], "pcm_s16le");
        assert_eq!(json["audio_format"]["sample_rate"], 16_000);
        assert_eq!(json["transcription_config"]["language"], "en");
        assert_eq!(json["translation_config"]["target_languages"][0], "de");
        assert_eq!(json["translation_config"]["enable_partials"], true);
    }

    #[test]
    fn translation_message_decodes() {
        let message = decode_server_message(
            r#"{"message":"AddTranslation","language":"es","results":[{"content":"Hola mundo"}]}"#,
        )
        .expect("decodes");
        assert_eq!(message.message, "AddTranslation");
        assert_eq!(message.language.as_deref(), Some("es"));
        assert_eq!(message.translation_text(), "Hola mundo");
    }

    #[test]
    fn transcript_message_decodes_alternatives() {
        let message = decode_server_message(
            r#"{"message":"AddTranscript","results":[{"alternatives":[{"content":"Hello"}]},{"alternatives":[{"content":"world"}]}]}"#,
        )
        .expect("decodes");
        assert_eq!(message.transcript_text(), "Hello world");
    }

    #[test]
    fn error_message_summarizes() {
        let message = decode_server_message(
            r#"{"message":"Error","type":"invalid_request","reason":"bad format"}"#,
        )
        .expect("decodes");
        assert_eq!(
            message.error_summary().as_deref(),
            Some("invalid_request: bad format")
        );
    }
}
