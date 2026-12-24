//! Connection config for the Inworld Realtime API.

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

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

/// Connection and session defaults for Inworld Realtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InworldConfig {
    /// Base64 API key (`INWORLD_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Realtime session endpoint without query parameters.
    pub endpoint: String,
    /// Target language for prompt-driven interpretation.
    pub target_language: String,
    /// Optional custom system instructions overriding the interpreter prompt.
    pub instructions: Option<String>,
}

impl Default for InworldConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://api.inworld.ai/api/v1/realtime/session".to_string(),
            target_language: "en".to_string(),
            instructions: None,
        }
    }
}

impl InworldConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `INWORLD_API_KEY`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `INWORLD_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("INWORLD_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "INWORLD_API_KEY environment variable required!".to_string(),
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

    /// Override the interpreter system prompt.
    pub fn with_instructions(&mut self, instructions: &str) -> &mut Self {
        self.instructions = Some(instructions.to_string());
        self
    }

    /// System instructions used for the session.
    pub fn effective_instructions(&self) -> String {
        self.instructions.clone().unwrap_or_else(|| {
            format!(
                "You are a real-time interpreter. Translate every user utterance into {} and speak the translation naturally. Do not answer questions, add explanations, or comment on the content. Only translate what was said.",
                self.target_language
            )
        })
    }

    /// Build the WebSocket handshake request with session key and Basic auth.
    pub(crate) fn request(&self) -> Result<Request> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or_default();
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!(
            "{}{}key=voice-{}&protocol=realtime",
            self.endpoint, separator, nanos
        );
        let mut request = url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let auth = HeaderValue::from_str(&format!("Basic {}", self.api_key))
            .map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("authorization"), auth);
        Ok(request)
    }

    /// Encoded PCM formats for Inworld Realtime (24 kHz mono base64 both ways).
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
        let cfg = InworldConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 24_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }

    #[test]
    fn test_default_instructions_mention_target_language() {
        let mut cfg = InworldConfig::default();
        cfg.with_target_language("it");
        assert!(cfg.effective_instructions().contains("into it"));
    }
}
