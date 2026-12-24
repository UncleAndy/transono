//! [`XaiProvider`] factory for xAI Grok Voice translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::xai::{XaiConfig, XaiSession};

/// [`Provider`] factory for xAI Grok Voice speech-to-speech sessions.
pub struct XaiProvider {
    config: XaiConfig,
}

impl XaiProvider {
    /// Wrap an xAI config as a provider factory.
    pub fn new(config: XaiConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for XaiProvider {
    type Session = XaiSession;

    async fn create_session(&self) -> Result<Self::Session> {
        XaiSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
