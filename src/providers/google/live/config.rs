//! Connection config for the Gemini Live speech-translation WebSocket API.

use std::collections::HashMap;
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

/// Connection and session defaults for the Gemini Live API.
///
/// Prefer [`Self::from_env`] when credentials come from the process
/// environment. Set the target language with [`Self::with_target_language`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeminiLiveConfig {
    /// API key (`GEMINI_API_KEY` when loaded via [`Self::from_env`]).
    pub api_key: String,
    /// Live model id (for example `gemini-4-live-translate`).
    pub model: String,
    /// WebSocket endpoint without query parameters.
    pub endpoint: String,
    /// Target BCP-47 language code for translated speech.
    pub target_language: String,
    /// Echo input audio that is already in the target language.
    pub echo_target_language: bool,
    /// Optional translation context / glossary instructions.
    pub system_instruction: Option<String>,
    /// Optional preset voice name for translated audio.
    pub voice_name: Option<String>,
    /// Extra HTTP headers merged into the handshake request.
    pub headers: HashMap<String, String>,
}

impl Default for GeminiLiveConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            model: "gemini-4-live-translate".to_string(),
            endpoint: "wss://generativelanguage.googleapis.com/ws/google.ai.generativelanguage.v1beta.GenerativeService.BidiGenerateContent"
                .to_string(),
            target_language: "en".to_string(),
            echo_target_language: false,
            system_instruction: None,
            voice_name: None,
            headers: HashMap::new(),
        }
    }
}

impl GeminiLiveConfig {
    /// Build a config from environment variables.
    ///
    /// Reads `GEMINI_API_KEY` and uses the public Live API endpoint with the
    /// `gemini-4-live-translate` model.
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if `GEMINI_API_KEY` is missing.
    pub fn from_env() -> Result<Self> {
        let api_key = match env::var("GEMINI_API_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "GEMINI_API_KEY environment variable required!".to_string(),
                ));
            }
        };

        Ok(Self {
            api_key,
            ..Self::default()
        })
    }

    /// Override the Live model id.
    pub fn with_model(&mut self, model: &str) -> &mut Self {
        self.model = model.to_string();
        self
    }

    /// Set the target translation language code.
    pub fn with_target_language(&mut self, language: &str) -> &mut Self {
        self.target_language = language.to_string();
        self
    }

    /// Enable or disable echoing input that is already in the target language.
    pub fn with_echo_target_language(&mut self, echo: bool) -> &mut Self {
        self.echo_target_language = echo;
        self
    }

    /// Set optional translation context / glossary instructions.
    pub fn with_system_instruction(&mut self, instruction: &str) -> &mut Self {
        self.system_instruction = Some(instruction.to_string());
        self
    }

    /// Set an optional preset voice name for translated audio.
    pub fn with_voice_name(&mut self, voice: &str) -> &mut Self {
        self.voice_name = Some(voice.to_string());
        self
    }

    /// Build the WebSocket handshake request with the API key query parameter.
    pub(crate) fn request(&self) -> Result<Request> {
        let separator = if self.endpoint.contains('?') {
            '&'
        } else {
            '?'
        };
        let url = format!("{}{}key={}", self.endpoint, separator, self.api_key);

        let mut request = url
            .into_client_request()
            .map_err(|e| ProtocolError::Other(e.to_string()))?;

        for (name, value) in &self.headers {
            let header_name = HeaderName::from_bytes(name.as_bytes())
                .map_err(ProtocolError::InvalidHeaderName)?;
            let header_value =
                HeaderValue::from_str(value).map_err(ProtocolError::InvalidHeaderValue)?;
            request.headers_mut().insert(header_name, header_value);
        }

        Ok(request)
    }

    /// Model resource name as expected by the setup message.
    pub(crate) fn model_resource(&self) -> String {
        if self.model.starts_with("models/") {
            self.model.clone()
        } else {
            format!("models/{}", self.model)
        }
    }

    /// Encoded PCM formats expected by Live Translate.
    ///
    /// Input is raw 16-bit PCM at 16 kHz; output is raw 16-bit PCM at 24 kHz.
    /// Both directions are base64-encoded inside JSON messages.
    pub fn audio_formats(&self) -> AudioFormats {
        let input = EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(16_000, Channels::Positioned(Position::FRONT_CENTER)),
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
    fn test_audio_formats_are_16k_in_24k_out() {
        let cfg = GeminiLiveConfig::default();
        let formats = cfg.audio_formats();

        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.input.spec().channels().count(), 1);
        assert_eq!(formats.output.spec().rate(), 24_000);
        assert_eq!(formats.output.spec().channels().count(), 1);
    }

    #[test]
    fn test_default_target_language_is_english() {
        let cfg = GeminiLiveConfig::default();
        assert_eq!(cfg.target_language, "en");
        assert!(!cfg.echo_target_language);
    }
}
