//! Connection config for the xAI Grok Voice Realtime API.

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

/// Connection and session defaults for Grok Speech to Speech.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XaiConfig {
    /// API key (`XAI_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// WebSocket endpoint without the model query parameter.
    pub endpoint: String,
    /// Grok voice model id.
    pub model: String,
    /// Built-in or custom voice id.
    pub voice: String,
    /// Target language for prompt-driven interpretation.
    pub target_language: String,
    /// Optional source language hint for input transcription.
    pub source_language: Option<String>,
    /// Optional custom system instructions overriding the interpreter prompt.
    pub instructions: Option<String>,
    /// Extra HTTP headers merged into the handshake request.
    pub headers: std::collections::HashMap<String, String>,
}

impl Default for XaiConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://api.grok.com/v1/realtime".to_string(),
            model: "grok-voice-latest".to_string(),
            voice: "eve".to_string(),
            target_language: "en".to_string(),
            source_language: None,
            instructions: None,
            headers: std::collections::HashMap::new(),
        }
    }
}

impl XaiConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `XAI_API_KEY` and uses the public Grok Voice endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `XAI_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("XAI_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "XAI_API_KEY environment variable required!".to_string(),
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

    /// Set an optional source language hint (BCP-47).
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = Some(language.to_string());
        self
    }

    /// Override the interpreter system prompt.
    pub fn with_instructions(&mut self, instructions: &str) -> &mut Self {
        self.instructions = Some(instructions.to_string());
        self
    }

    /// Set the voice id used for spoken output.
    pub fn with_voice(&mut self, voice: &str) -> &mut Self {
        self.voice = voice.to_string();
        self
    }

    /// System instructions used for the session.
    ///
    /// Defaults to a prompt that asks the model to act as a simultaneous
    /// interpreter into [`Self::target_language`].
    pub fn effective_instructions(&self) -> String {
        self.instructions.clone().unwrap_or_else(|| {
            format!(
                "You are a real-time interpreter. Translate every user utterance into {} and speak the translation naturally. Do not answer questions, add explanations, or comment on the content. Only translate what was said.",
                self.target_language
            )
        })
    }

    /// Build the WebSocket handshake request with model and bearer auth.
    pub(crate) fn request(&self) -> Result<Request> {
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!("{}{}model={}", self.endpoint, separator, self.model);
        let mut request = url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;

        let auth = HeaderValue::from_str(&format!("Bearer {}", self.api_key))
            .map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("authorization"), auth);

        for (name, value) in &self.headers {
            let header_name = HeaderName::from_bytes(name.as_bytes())
                .map_err(ProtocolError::InvalidHeaderName)?;
            let header_value =
                HeaderValue::from_str(value).map_err(ProtocolError::InvalidHeaderValue)?;
            request.headers_mut().insert(header_name, header_value);
        }

        Ok(request)
    }

    /// Encoded PCM formats for Grok Voice (24 kHz mono base64 both ways).
    pub fn audio_formats(&self) -> AudioFormats {
        let format = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(24_000, Channels::Positioned(Position::FRONT_CENTER)),
        );
        AudioFormats::symmetric(format)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_are_24k_both_ways() {
        let cfg = XaiConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 24_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
        assert_eq!(formats.input.spec().channels().count(), 1);
        assert_eq!(formats.output.spec().channels().count(), 1);
    }

    #[test]
    fn test_default_instructions_mention_target_language() {
        let mut cfg = XaiConfig::default();
        cfg.with_target_language("de");
        let prompt = cfg.effective_instructions();
        assert!(prompt.contains("into de"));
    }

    #[test]
    fn test_custom_instructions_override_default() {
        let mut cfg = XaiConfig::default();
        cfg.with_instructions("Translate literally.");
        assert_eq!(cfg.effective_instructions(), "Translate literally.");
    }
}
