//! [`GeminiLiveProvider`] factory for Gemini Live speech-translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::google::live::{GeminiLiveConfig, GeminiLiveSession};

/// [`Provider`] factory for Gemini Live Translate sessions.
pub struct GeminiLiveProvider {
    config: GeminiLiveConfig,
}

impl GeminiLiveProvider {
    /// Wrap a Gemini Live config as a provider factory.
    pub fn new(config: GeminiLiveConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for GeminiLiveProvider {
    type Session = GeminiLiveSession;

    async fn create_session(&self) -> Result<Self::Session> {
        GeminiLiveSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
