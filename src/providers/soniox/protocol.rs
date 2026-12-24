//! Soniox STT/TTS JSON payload builders and event decoders.

use serde::{Deserialize, Serialize};

use crate::core::error::{ProtocolError, Result};
use crate::providers::soniox::config::SonioxConfig;

/// Build the Soniox STT start request JSON.
pub fn stt_start_request(config: &SonioxConfig) -> Result<String> {
    let request = SttStartRequest {
        model: config.stt_model.clone(),
        audio_format: "pcm_s16le",
        sample_rate: config.input_sample_rate,
        num_channels: 1,
        language_hints: config
            .source_language
            .as_ref()
            .map(|lang| vec![lang.clone()]),
        enable_endpoint_detection: true,
        translation: TranslationConfig {
            translation_type: "one_way",
            target_language: config.target_language.clone(),
        },
    };
    serde_json::to_string(&request).map_err(|e| ProtocolError::Json(e).into())
}

/// Build the Soniox TTS stream configuration JSON.
pub fn tts_start_request(config: &SonioxConfig, stream_id: &str) -> Result<String> {
    let request = TtsStartRequest {
        model: config.tts_model.clone(),
        language: config.target_language.clone(),
        voice: config.voice.clone(),
        audio_format: "pcm_s16le",
        sample_rate: 24_000,
        stream_id: stream_id.to_string(),
    };
    serde_json::to_string(&request).map_err(|e| ProtocolError::Json(e).into())
}

/// Build a Soniox TTS text chunk JSON.
pub fn tts_text_request(text: &str, stream_id: &str, text_end: bool) -> Result<String> {
    let request = TtsTextRequest {
        text,
        text_end,
        stream_id: stream_id.to_string(),
    };
    serde_json::to_string(&request).map_err(|e| ProtocolError::Json(e).into())
}

/// Decode a Soniox STT server response.
pub fn decode_stt_event(text: &str) -> Result<SonioxSttEvent> {
    serde_json::from_str(text).map_err(|e| {
        ProtocolError::Other(format!(
            "{}: {}",
            e,
            text.chars().take(300).collect::<String>()
        ))
        .into()
    })
}

/// Decode a Soniox TTS server response.
pub fn decode_tts_event(text: &str) -> Result<SonioxTtsEvent> {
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
struct SttStartRequest {
    model: String,
    audio_format: &'static str,
    sample_rate: u32,
    num_channels: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    language_hints: Option<Vec<String>>,
    enable_endpoint_detection: bool,
    translation: TranslationConfig,
}

#[derive(Debug, Serialize)]
struct TranslationConfig {
    #[serde(rename = "type")]
    translation_type: &'static str,
    target_language: String,
}

#[derive(Debug, Serialize)]
struct TtsStartRequest {
    model: String,
    language: String,
    voice: String,
    audio_format: &'static str,
    sample_rate: u32,
    stream_id: String,
}

#[derive(Debug, Serialize)]
struct TtsTextRequest<'a> {
    text: &'a str,
    text_end: bool,
    stream_id: String,
}

/// Soniox STT server response.
#[derive(Debug, Deserialize, Default)]
pub struct SonioxSttEvent {
    /// Token updates in this response.
    #[serde(default)]
    pub tokens: Vec<SonioxToken>,
    /// Stream finished flag.
    #[serde(default)]
    pub finished: bool,
    /// Error code when the response is an error.
    #[serde(default)]
    pub error_code: Option<i32>,
    /// Error type string.
    #[serde(default)]
    pub error_type: Option<String>,
    /// Error message string.
    #[serde(default)]
    pub error_message: Option<String>,
}

/// One Soniox transcription/translation token.
#[derive(Debug, Deserialize)]
pub struct SonioxToken {
    /// Token text.
    pub text: String,
    /// Whether this token is finalized.
    #[serde(default)]
    pub is_final: bool,
    /// `original`, `translation`, or `none`.
    #[serde(default)]
    pub translation_status: Option<String>,
    /// Token language when reported.
    #[serde(default)]
    pub language: Option<String>,
}

/// Soniox TTS server response.
#[derive(Debug, Deserialize, Default)]
pub struct SonioxTtsEvent {
    /// Base64 PCM audio chunk.
    #[serde(default)]
    pub audio: Option<String>,
    /// Last audio chunk of the stream.
    #[serde(default)]
    pub audio_end: bool,
    /// Stream terminated.
    #[serde(default)]
    pub terminated: bool,
    /// Stream identifier.
    #[serde(default)]
    pub stream_id: Option<String>,
    /// Error code when the response is an error.
    #[serde(default)]
    pub error_code: Option<i32>,
    /// Error type string.
    #[serde(default)]
    pub error_type: Option<String>,
    /// Error message string.
    #[serde(default)]
    pub error_message: Option<String>,
}

impl SonioxSttEvent {
    /// Format an error response for display, if this is one.
    pub fn error_summary(&self) -> Option<String> {
        self.error_message.as_ref().map(|message| {
            let kind = self.error_type.as_deref().unwrap_or("error");
            match self.error_code {
                Some(code) => format!("{kind}: {message} (code {code})"),
                None => format!("{kind}: {message}"),
            }
        })
    }
}

impl SonioxTtsEvent {
    /// Format an error response for display, if this is one.
    pub fn error_summary(&self) -> Option<String> {
        self.error_message.as_ref().map(|message| {
            let kind = self.error_type.as_deref().unwrap_or("error");
            match self.error_code {
                Some(code) => format!("{kind}: {message} (code {code})"),
                None => format!("{kind}: {message}"),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stt_request_contains_model_and_one_way_translation() {
        let mut cfg = SonioxConfig::default();
        cfg.with_target_language("es").with_source_language("en");
        let json: serde_json::Value =
            serde_json::from_str(&stt_start_request(&cfg).expect("request builds"))
                .expect("request is JSON");

        assert_eq!(json["model"], "stt-rt-v6");
        assert_eq!(json["audio_format"], "pcm_s16le");
        assert_eq!(json["sample_rate"], 24_000);
        assert_eq!(json["num_channels"], 1);
        assert_eq!(json["translation"]["type"], "one_way");
        assert_eq!(json["translation"]["target_language"], "es");
        assert_eq!(json["language_hints"][0], "en");
    }

    #[test]
    fn tts_request_contains_voice_and_stream_id() {
        let mut cfg = SonioxConfig::default();
        cfg.with_target_language("de").with_voice("Adrian");
        let json: serde_json::Value =
            serde_json::from_str(&tts_start_request(&cfg, "stream-1").expect("request builds"))
                .expect("request is JSON");
        assert_eq!(json["model"], "tts-rt-v2");
        assert_eq!(json["language"], "de");
        assert_eq!(json["voice"], "Adrian");
        assert_eq!(json["audio_format"], "pcm_s16le");
        assert_eq!(json["sample_rate"], 24_000);
        assert_eq!(json["stream_id"], "stream-1");
    }

    #[test]
    fn tts_text_request_serializes_chunk() {
        let json: serde_json::Value =
            serde_json::from_str(&tts_text_request("hola", "stream-1", false).expect("builds"))
                .expect("request is JSON");
        assert_eq!(json["text"], "hola");
        assert_eq!(json["text_end"], false);
        assert_eq!(json["stream_id"], "stream-1");
    }

    #[test]
    fn stt_event_decodes_tokens_and_errors() {
        let event = decode_stt_event(
            r#"{"tokens":[{"text":"Bonjour","is_final":true,"translation_status":"translation"}]}"#,
        )
        .expect("event decodes");
        assert_eq!(event.tokens[0].text, "Bonjour");
        assert!(event.tokens[0].is_final);
        assert_eq!(
            event.tokens[0].translation_status.as_deref(),
            Some("translation")
        );

        let error = decode_stt_event(
            r#"{"tokens":[],"error_code":400,"error_type":"invalid_request","error_message":"Missing model"}"#,
        )
        .expect("error decodes");
        assert_eq!(
            error.error_summary().as_deref(),
            Some("invalid_request: Missing model (code 400)")
        );
    }

    #[test]
    fn tts_event_decodes_audio_and_termination() {
        let event = decode_tts_event(r#"{"audio":"AAAA","audio_end":true,"stream_id":"stream-1"}"#)
            .expect("event decodes");
        assert_eq!(event.audio.as_deref(), Some("AAAA"));
        assert!(event.audio_end);

        let terminated =
            decode_tts_event(r#"{"terminated":true,"stream_id":"stream-1"}"#).expect("decodes");
        assert!(terminated.terminated);
    }
}
