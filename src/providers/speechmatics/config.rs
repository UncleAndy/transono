//! Connection config for Speechmatics realtime translation.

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

/// Connection and recognition defaults for Speechmatics realtime translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeechmaticsConfig {
    /// API key (`SPEECHMATICS_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Realtime WebSocket endpoint.
    pub endpoint: String,
    /// Recognition model id (`standard`, `enhanced`, ...).
    pub model: String,
    /// Source language code.
    pub source_language: String,
    /// Target translation language code.
    pub target_language: String,
    /// Input sample rate in Hz for raw PCM16 audio.
    pub input_sample_rate: u32,
}

impl Default for SpeechmaticsConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://global.rt.speechmatics.com/v2/".to_string(),
            model: "enhanced".to_string(),
            source_language: "en".to_string(),
            target_language: "en".to_string(),
            input_sample_rate: 16_000,
        }
    }
}

impl SpeechmaticsConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `SPEECHMATICS_API_KEY` and uses the public global endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `SPEECHMATICS_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("SPEECHMATICS_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "SPEECHMATICS_API_KEY environment variable required!".to_string(),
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

    /// Set the source language code.
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = language.to_string();
        self
    }

    /// Set the recognition model id.
    pub fn with_model(&mut self, model: &str) -> &mut Self {
        self.model = model.to_string();
        self
    }

    /// Build the WebSocket handshake request with bearer authentication.
    pub(crate) fn request(&self) -> Result<Request> {
        let mut request = self
            .endpoint
            .clone()
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let auth = HeaderValue::from_str(&format!("Bearer {}", self.api_key))
            .map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("authorization"), auth);
        Ok(request)
    }

    /// Encoded formats: raw PCM16 binary input; text-only output (dummy
    /// 24 kHz base64 format to keep the line pipeline valid).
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_use_raw_input_and_dummy_output() {
        let cfg = SpeechmaticsConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.encoding(), BinaryEncoding::Binary);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }
}
