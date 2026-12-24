//! Connection config for AWS Nova Sonic (Bedrock bidirectional stream).

use std::env;

use serde::{Deserialize, Serialize};
use symphonia::core::audio::{AudioSpec, Channels, Position};

use crate::audio::{
    AudioCodec, AudioContainer, BinaryEncoding, EncodedAudioFormat, Endianness, PcmFormat,
};
use crate::core::error::{CoreError, Result};
use crate::core::provider::AudioFormats;

/// AWS Nova Sonic connection and session defaults.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AwsNovaConfig {
    /// AWS region (for example `us-east-1`).
    pub region: String,
    /// Bedrock model id.
    pub model_id: String,
    /// AWS access key id (`AWS_ACCESS_KEY_ID` when loaded via [`Self::from_env`]).
    pub access_key: String,
    /// AWS secret access key (`AWS_SECRET_ACCESS_KEY`).
    pub secret_access_key: String,
    /// Optional AWS session token (`AWS_SESSION_TOKEN`).
    pub session_token: Option<String>,
    /// Target language for prompt-driven interpretation.
    pub target_language: String,
    /// Nova Sonic voice id.
    pub voice_id: String,
    /// Input sample rate in Hz (Nova Sonic uses 16 kHz).
    pub input_sample_rate: u32,
    /// Output sample rate in Hz (Nova Sonic uses 24 kHz).
    pub output_sample_rate: u32,
    /// Optional custom system instructions overriding the interpreter prompt.
    pub instructions: Option<String>,
}

impl Default for AwsNovaConfig {
    fn default() -> Self {
        Self {
            region: "us-east-1".to_string(),
            model_id: "amazon.nova-2-sonic-v1:0".to_string(),
            access_key: String::new(),
            secret_access_key: String::new(),
            session_token: None,
            target_language: "en".to_string(),
            voice_id: "matthew".to_string(),
            input_sample_rate: 16_000,
            output_sample_rate: 24_000,
            instructions: None,
        }
    }
}

impl AwsNovaConfig {
    /// Build a config from AWS environment variables.
    ///
    /// Reads `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY`, optional
    /// `AWS_SESSION_TOKEN`, and optional `AWS_REGION` (default `us-east-1`).
    ///
    /// # Errors
    ///
    /// Returns [`CoreError::Internal`] if credentials are missing.
    pub fn from_env() -> Result<Self> {
        let access_key = match env::var("AWS_ACCESS_KEY_ID") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "AWS_ACCESS_KEY_ID environment variable required!".to_string(),
                ));
            }
        };
        let secret_access_key = match env::var("AWS_SECRET_ACCESS_KEY") {
            Ok(key) => key,
            Err(_) => {
                return Err(CoreError::Internal(
                    "AWS_SECRET_ACCESS_KEY environment variable required!".to_string(),
                ));
            }
        };
        let mut config = Self {
            access_key,
            secret_access_key,
            session_token: env::var("AWS_SESSION_TOKEN").ok(),
            ..Self::default()
        };
        if let Ok(region) = env::var("AWS_REGION") {
            config.region = region;
        }
        Ok(config)
    }

    /// Set the target translation language code.
    pub fn with_target_language(&mut self, language: &str) -> &mut Self {
        self.target_language = language.to_string();
        self
    }

    /// Set the AWS region.
    pub fn with_region(&mut self, region: &str) -> &mut Self {
        self.region = region.to_string();
        self
    }

    /// Set the Nova Sonic voice id.
    pub fn with_voice_id(&mut self, voice: &str) -> &mut Self {
        self.voice_id = voice.to_string();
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

    /// Bedrock runtime host for the configured region.
    pub(crate) fn host(&self) -> String {
        format!("bedrock-runtime.{}.amazonaws.com", self.region)
    }

    /// Encoded formats: base64 PCM16 16 kHz input; base64 PCM16 24 kHz output.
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
            AudioSpec::new(
                self.output_sample_rate,
                Channels::Positioned(Position::FRONT_CENTER),
            ),
        );
        AudioFormats::new(input, output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_audio_formats_are_16k_in_24k_out_base64() {
        let cfg = AwsNovaConfig::default();
        let formats = cfg.audio_formats();
        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
        assert_eq!(formats.input.encoding(), BinaryEncoding::Base64);
        assert_eq!(formats.output.encoding(), BinaryEncoding::Base64);
    }

    #[test]
    fn test_default_instructions_mention_target_language() {
        let mut cfg = AwsNovaConfig::default();
        cfg.with_target_language("es");
        assert!(cfg.effective_instructions().contains("into es"));
    }
}
