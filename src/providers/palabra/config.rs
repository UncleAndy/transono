//! Connection config for the Palabra speech-to-speech WebSocket API.

use std::env;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use symphonia::core::audio::{AudioSpec, Channels, Position};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;

use crate::audio::{
    AudioCodec, AudioContainer, BinaryEncoding, EncodedAudioFormat, Endianness, PcmFormat,
};
use crate::core::error::{CoreError, ProtocolError, Result};
use crate::core::provider::AudioFormats;

/// Connection and task defaults for the Palabra streaming translation API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PalabraConfig {
    /// API key (`PALABRA_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Base WebSocket endpoint (without the per-connection hash segment).
    pub endpoint: String,
    /// Target language code for translated speech.
    pub target_language: String,
    /// Source language code, or `auto` for automatic language detection.
    pub source_language: String,
    /// Voice id used for translated speech.
    pub voice_id: String,
    /// Input sample rate in Hz (16000–48000).
    pub input_sample_rate: u32,
    /// Optional fixed server-distribution hash; generated when omitted.
    pub stream_hash: Option<String>,
}

impl Default for PalabraConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://streaming.palabra.ai/streaming-api".to_string(),
            target_language: "en".to_string(),
            source_language: "auto".to_string(),
            voice_id: "default_low".to_string(),
            input_sample_rate: 24_000,
            stream_hash: None,
        }
    }
}

impl PalabraConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `PALABRA_API_KEY` and uses production Palabra defaults.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `PALABRA_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("PALABRA_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "PALABRA_API_KEY environment variable required!".to_string(),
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

    /// Set the source language code (or `auto`).
    pub fn with_source_language(&mut self, language: &str) -> &mut Self {
        self.source_language = language.to_string();
        self
    }

    /// Set the TTS voice id used for translated audio.
    pub fn with_voice_id(&mut self, voice_id: &str) -> &mut Self {
        self.voice_id = voice_id.to_string();
        self
    }

    /// Set the input sample rate in Hz (16000–48000).
    pub fn with_input_sample_rate(&mut self, sample_rate: u32) -> &mut Self {
        self.input_sample_rate = sample_rate;
        self
    }

    /// Build the WebSocket handshake request with token and hashed path.
    pub(crate) fn request(&self) -> Result<Request> {
        let hash = self.stream_hash.clone().unwrap_or_else(|| {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or_default();
            format!("transono-{nanos}")
        });
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!(
            "{}/{}/v1/speech-to-speech/stream{}token={}",
            self.endpoint.trim_end_matches('/'),
            hash,
            separator,
            self.api_key
        );

        Ok(url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?)
    }

    /// Encoded PCM formats expected by the Palabra session.
    ///
    /// Input uses the configured sample rate; output is fixed at 24 kHz mono
    /// PCM16. Both directions are base64-encoded inside JSON messages.
    pub fn audio_formats(&self) -> AudioFormats {
        let input = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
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
    fn test_audio_formats_use_configured_input_and_24k_output() {
        let mut cfg = PalabraConfig::default();
        cfg.with_input_sample_rate(16_000);
        let formats = cfg.audio_formats();

        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.spec().channels().count(), 1);
        assert_eq!(formats.output.spec().rate(), 24_000);
        assert_eq!(formats.output.spec().channels().count(), 1);
    }

    #[test]
    fn test_default_source_language_is_auto() {
        let cfg = PalabraConfig::default();
        assert_eq!(cfg.source_language, "auto");
        assert_eq!(cfg.voice_id, "default_low");
    }
}
