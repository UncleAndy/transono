//! Connection config for AssemblyAI streaming translation via LLM Gateway.

use std::env;

use http::{HeaderName, HeaderValue};
use serde::{Deserialize, Serialize};
use symphonia::core::audio::{AudioSpec, Channels, Position};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use crate::audio::{
    AudioCodec, AudioContainer, BinaryEncoding, EncodedAudioFormat, Endianness, PcmFormat,
};
use crate::core::error::{CoreError, ProtocolError, Result};
use crate::core::provider::AudioFormats;

/// Connection and LLM Gateway defaults for AssemblyAI streaming translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyAiConfig {
    /// API key (`ASSEMBLYAI_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Streaming WebSocket endpoint.
    pub endpoint: String,
    /// Streaming speech model id.
    pub speech_model: String,
    /// LLM Gateway model id used for translation.
    pub llm_model: String,
    /// Source language code used in the translation prompt.
    pub source_language: String,
    /// Target translation language code.
    pub target_language: String,
    /// Optional custom prompt; must contain `{{turn}}`.
    pub prompt: Option<String>,
    /// Input sample rate in Hz for raw PCM16 audio.
    pub input_sample_rate: u32,
    /// Maximum translation tokens.
    pub max_tokens: u32,
}

impl Default for AssemblyAiConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://streaming.assemblyai.com/v3/ws".to_string(),
            speech_model: "assemblyai-stt-3-7-realtime-agent".to_string(),
            llm_model: "gemini-2.5-flash-lite".to_string(),
            source_language: "en".to_string(),
            target_language: "en".to_string(),
            prompt: None,
            input_sample_rate: 16_000,
            max_tokens: 400,
        }
    }
}

impl AssemblyAiConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `ASSEMBLYAI_API_KEY`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `ASSEMBLYAI_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("ASSEMBLYAI_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "ASSEMBLYAI_API_KEY environment variable required!".to_string(),
                ));
            }
        };

        Ok(Self {
            api_key,
            ..Self::default()
        })
    }

    /// Set the target translation language code.
    pub fn with_target_language(&mut self, language: &str) -> &mut Self {
        self.target_language = language.to_string();
        self
    }

    /// Set the source language code used in the prompt.
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = language.to_string();
        self
    }

    /// Override the translation prompt.
    pub fn with_prompt(&mut self, prompt: &str) -> &mut Self {
        self.prompt = Some(prompt.to_string());
        self
    }

    /// Prompt sent to LLM Gateway for each final turn.
    pub fn effective_prompt(&self) -> String {
        self.prompt.clone().unwrap_or_else(|| {
            format!(
                "Translate the following {} into natural {} and reply with only the translation: {{{{turn}}}}",
                self.source_language, self.target_language
            )
        })
    }

    /// Build the WebSocket handshake request with query parameters and auth.
    pub(crate) fn request(&self) -> Result<Request> {
        let llm_gateway = serde_json::json!({
            "model": self.llm_model,
            "prompt": self.effective_prompt(),
            "max_tokens": self.max_tokens,
        });
        let gateway = serde_json::to_string(&llm_gateway).map_err(ProtocolError::Json)?;

        let query = format!(
            "speech_model={}&sample_rate={}&llm_gateway={}",
            encode_query(&self.speech_model),
            self.input_sample_rate,
            encode_query(&gateway),
        );
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!("{}{}{}", self.endpoint, separator, query);
        let mut request = url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let auth =
            HeaderValue::from_str(&self.api_key).map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("authorization"), auth);
        Ok(request)
    }

    /// Encoded formats: raw PCM16 binary input; text-only dummy 24 kHz output.
    pub fn audio_formats(&self) -> AudioFormats {
        let input = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Binary,
            AudioSpec::new(
                self.input_sample_rate,
                Channels::Positioned(Position::FRONT_CENTER),
            ),
        );
        let output = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(24_000, Channels::Positioned(Position::FRONT_CENTER)),
        );
        AudioFormats::new(input, output)
    }
}

fn encode_query(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_use_raw_input_and_dummy_output() {
        let cfg = AssemblyAiConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.encoding(), BinaryEncoding::Binary);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }

    #[test]
    fn test_default_prompt_contains_turn_template_and_languages() {
        let mut cfg = AssemblyAiConfig::default();
        cfg.with_source_language("ru").with_target_language("en");
        let prompt = cfg.effective_prompt();
        assert!(prompt.contains("ru"));
        assert!(prompt.contains("en"));
        assert!(prompt.contains("{{turn}}"));
    }
}
