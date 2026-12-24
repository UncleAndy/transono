//! Connection config for Soniox STT translation + TTS.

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

/// Connection and session defaults for Soniox speech translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SonioxConfig {
    /// API key (`SONIOX_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Speech-to-text WebSocket endpoint.
    pub stt_endpoint: String,
    /// Text-to-speech WebSocket endpoint.
    pub tts_endpoint: String,
    /// STT model id.
    pub stt_model: String,
    /// TTS model id.
    pub tts_model: String,
    /// Target translation language code.
    pub target_language: String,
    /// Optional source language hint.
    pub source_language: Option<String>,
    /// Soniox TTS voice name.
    pub voice: String,
    /// Input sample rate in Hz for the raw PCM16 STT stream.
    pub input_sample_rate: u32,
}

impl Default for SonioxConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            stt_endpoint: "wss://stt-rt.soniox.com/transcribe-websocket".to_string(),
            tts_endpoint: "wss://tts-rt.soniox.com/tts-websocket".to_string(),
            stt_model: "stt-rt-v6".to_string(),
            tts_model: "tts-rt-v2".to_string(),
            target_language: "en".to_string(),
            source_language: None,
            voice: "Adrian".to_string(),
            input_sample_rate: 24_000,
        }
    }
}

impl SonioxConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `SONIOX_API_KEY` and uses production Soniox endpoints.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `SONIOX_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("SONIOX_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "SONIOX_API_KEY environment variable required!".to_string(),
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

    /// Set an optional source language hint.
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = Some(language.to_string());
        self
    }

    /// Set the TTS voice name.
    pub fn with_voice(&mut self, voice: &str) -> &mut Self {
        self.voice = voice.to_string();
        self
    }

    /// Build a handshake request for `endpoint` with bearer authentication.
    pub(crate) fn request(&self, endpoint: &str) -> Result<Request> {
        let mut request = endpoint
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let auth = HeaderValue::from_str(&format!("Bearer {}", self.api_key))
            .map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("authorization"), auth);
        Ok(request)
    }

    /// Encoded audio formats: raw PCM16 binary in, base64 PCM16 24 kHz out.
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
    fn test_audio_formats_use_binary_input_and_base64_output() {
        let mut cfg = SonioxConfig::default();
        cfg.input_sample_rate = 16_000;
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.encoding(), BinaryEncoding::Binary);
        assert_eq!(formats.output.spec().rate(), 24_000);
        assert_eq!(formats.output.encoding(), BinaryEncoding::Base64);
    }

    #[test]
    fn test_default_models_and_voice() {
        let cfg = SonioxConfig::default();
        assert_eq!(cfg.stt_model, "stt-rt-v6");
        assert_eq!(cfg.tts_model, "tts-rt-v2");
        assert_eq!(cfg.voice, "Adrian");
    }
}
