//! Connection config for ElevenLabs Realtime Translation.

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

/// Connection and session defaults for ElevenLabs Realtime Translation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ElevenLabsConfig {
    /// API key (`ELEVENLABS_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// WebSocket endpoint including path.
    pub endpoint: String,
    /// Target translation language code.
    pub target_language: String,
    /// Optional source language code.
    pub source_language: Option<String>,
    /// Optional voice id for translated speech.
    pub voice_id: Option<String>,
    /// Input audio format query value (for example `pcm_16000`).
    pub input_format: String,
    /// Output audio format query value (for example `pcm_24000`).
    pub output_format: String,
    /// TTS model id.
    pub tts_model_id: String,
    /// STT model id.
    pub stt_model_id: String,
    /// Translation eagerness (`low`, `medium`, `high`).
    pub eagerness: String,
}

impl Default for ElevenLabsConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            endpoint: "wss://api.elevenlabs.io/v1/translation/realtime".to_string(),
            target_language: "en".to_string(),
            source_language: None,
            voice_id: None,
            input_format: "pcm_16000".to_string(),
            output_format: "pcm_24000".to_string(),
            tts_model_id: "eleven_v4_turbo".to_string(),
            stt_model_id: "scribe_v3_live".to_string(),
            eagerness: "medium".to_string(),
        }
    }
}

impl ElevenLabsConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `ELEVENLABS_API_KEY` and uses the public realtime translation
    /// endpoint.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `ELEVENLABS_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("ELEVENLABS_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "ELEVENLABS_API_KEY environment variable required!".to_string(),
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
        self.source_language = Some(language.to_string());
        self
    }

    /// Set the voice id for translated speech.
    pub fn with_voice_id(&mut self, voice_id: &str) -> &mut Self {
        self.voice_id = Some(voice_id.to_string());
        self
    }

    /// Set input format query value (for example `pcm_16000`).
    pub fn with_input_format(&mut self, format: &str) -> &mut Self {
        self.input_format = format.to_string();
        self
    }

    /// Set output format query value (for example `pcm_24000`).
    pub fn with_output_format(&mut self, format: &str) -> &mut Self {
        self.output_format = format.to_string();
        self
    }

    /// Parse a PCM format name such as `pcm_16000` into a sample rate.
    pub fn sample_rate_from_format(format: &str) -> Option<u32> {
        format.strip_prefix("pcm_")?.parse().ok()
    }

    /// Build the WebSocket handshake request with query parameters and API key.
    pub(crate) fn request(&self) -> Result<Request> {
        let mut query = vec![
            ("target_language".to_string(), self.target_language.clone()),
            ("input_format".to_string(), self.input_format.clone()),
            ("output_format".to_string(), self.output_format.clone()),
            ("tts_model_id".to_string(), self.tts_model_id.clone()),
            ("stt_model_id".to_string(), self.stt_model_id.clone()),
            ("eagerness".to_string(), self.eagerness.clone()),
        ];
        if let Some(source) = &self.source_language {
            query.push(("source_language".to_string(), source.clone()));
        }
        if let Some(voice) = &self.voice_id {
            query.push(("voice_id".to_string(), voice.clone()));
        }
        let query_string = query
            .into_iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("&");
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!("{}{}{}", self.endpoint, separator, query_string);
        let mut request = url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;
        let header =
            HeaderValue::from_str(&self.api_key).map_err(ProtocolError::InvalidHeaderValue)?;
        request
            .headers_mut()
            .insert(HeaderName::from_static("xi-api-key"), header);
        Ok(request)
    }

    /// Encoded PCM formats derived from `input_format`/`output_format`.
    pub fn audio_formats(&self) -> AudioFormats {
        let input_rate = Self::sample_rate_from_format(&self.input_format).unwrap_or(16_000);
        let output_rate = Self::sample_rate_from_format(&self.output_format).unwrap_or(24_000);
        let input = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(input_rate, Channels::Positioned(Position::FRONT_CENTER)),
        );
        let output = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(output_rate, Channels::Positioned(Position::FRONT_CENTER)),
        );
        AudioFormats::new(input, output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_follow_configured_format_names() {
        let mut cfg = ElevenLabsConfig::default();
        cfg.with_input_format("pcm_16000")
            .with_output_format("pcm_24000");
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }

    #[test]
    fn test_sample_rate_parser() {
        assert_eq!(
            ElevenLabsConfig::sample_rate_from_format("pcm_44100"),
            Some(44_100)
        );
        assert_eq!(ElevenLabsConfig::sample_rate_from_format("mp3"), None);
    }
}
