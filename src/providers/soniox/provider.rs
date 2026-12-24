//! [`SonioxProvider`] factory for Soniox speech-translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::soniox::{SonioxConfig, SonioxSession};

/// [`Provider`] factory for Soniox STT-translation + TTS sessions.
pub struct SonioxProvider {
    config: SonioxConfig,
}

impl SonioxProvider {
    /// Wrap a Soniox config as a provider factory.
    pub fn new(config: SonioxConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for SonioxProvider {
    type Session = SonioxSession;

    async fn create_session(&self) -> Result<Self::Session> {
        SonioxSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
