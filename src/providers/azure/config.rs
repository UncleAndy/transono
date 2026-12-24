//! Connection config for the Azure Voice Live Realtime API.

use std::env;

use serde::{Deserialize, Serialize};
use symphonia::core::audio::{AudioSpec, Channels, Position};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use crate::audio::{
    AudioCodec, AudioContainer, BinaryEncoding, EncodedAudioFormat, Endianness, PcmFormat,
};
use crate::core::error::{CoreError, ProtocolError, Result};
use crate::core::provider::AudioFormats;

/// Connection and session defaults for Azure Voice Live.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AzureConfig {
    /// API key (`AZURE_VOICE_LIVE_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Voice Live endpoint including resource host, for example
    /// `wss://<resource>.services.ai.azure.com/voice-live/realtime`.
    pub endpoint: String,
    /// API version query parameter.
    pub api_version: String,
    /// Model id, for example `gpt-realtime`.
    pub model: String,
    /// Azure voice name for spoken output.
    pub voice: String,
    /// Target language for prompt-driven interpretation.
    pub target_language: String,
    /// Optional source language for input transcription.
    pub source_language: Option<String>,
    /// Optional custom system instructions overriding the interpreter prompt.
    pub instructions: Option<String>,
}

impl Default for AzureConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: String::new(),
            api_version: "2026-04-10".to_string(),
            model: "gpt-realtime".to_string(),
            voice: "en-US-Ava:DragonHDLatestNeural".to_string(),
            target_language: "en".to_string(),
            source_language: None,
            instructions: None,
        }
    }
}

impl AzureConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `AZURE_VOICE_LIVE_API_KEY` and `AZURE_VOICE_LIVE_ENDPOINT`.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if either variable is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("AZURE_VOICE_LIVE_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "AZURE_VOICE_LIVE_API_KEY environment variable required!".to_string(),
                ));
            }
        };
        let endpoint = match env::var("AZURE_VOICE_LIVE_ENDPOINT") {
            Ok(value) => value,
            Err(_) => {
                return Err(CoreError::Internal(
                    "AZURE_VOICE_LIVE_ENDPOINT environment variable required!".to_string(),
                ));
            }
        };

        Ok(Self {
            api_key,
            endpoint,
            ..Self::default()
        })
    }

    /// Set the target translation language code.
    pub fn with_target_language(&mut self, language: &str) -> &mut Self {
        self.target_language = language.to_string();
        self
    }

    /// Set an optional source language hint.
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = Some(language.to_string());
        self
    }

    /// Set the Azure voice name.
    pub fn with_voice(&mut self, voice: &str) -> &mut Self {
        self.voice = voice.to_string();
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

    /// Build the WebSocket handshake request with API key and model query params.
    pub(crate) fn request(&self) -> Result<Request> {
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!(
            "{}{}api-version={}&model={}&api-key={}",
            self.endpoint, separator, self.api_version, self.model, self.api_key
        );
        Ok(url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?)
    }

    /// Encoded PCM formats for Voice Live (24 kHz mono base64 both ways).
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
        let cfg = AzureConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 24_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }

    #[test]
    fn test_default_instructions_mention_target_language() {
        let mut cfg = AzureConfig::default();
        cfg.with_target_language("fr");
        assert!(cfg.effective_instructions().contains("into fr"));
    }
}
