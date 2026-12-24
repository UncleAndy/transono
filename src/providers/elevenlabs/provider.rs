//! [`ElevenLabsProvider`] factory for realtime translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::elevenlabs::{ElevenLabsConfig, ElevenLabsSession};

/// [`Provider`] factory for ElevenLabs Realtime Translation sessions.
pub struct ElevenLabsProvider {
    config: ElevenLabsConfig,
}

impl ElevenLabsProvider {
    /// Wrap an ElevenLabs config as a provider factory.
    pub fn new(config: ElevenLabsConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for ElevenLabsProvider {
    type Session = ElevenLabsSession;

    async fn create_session(&self) -> Result<Self::Session> {
        ElevenLabsSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
