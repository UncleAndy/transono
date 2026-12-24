//! [`PalabraProvider`] factory for Palabra speech-translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::palabra::{PalabraConfig, PalabraSession};

/// [`Provider`] factory for Palabra speech-to-speech translation sessions.
pub struct PalabraProvider {
    config: PalabraConfig,
}

impl PalabraProvider {
    /// Wrap a Palabra config as a provider factory.
    pub fn new(config: PalabraConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for PalabraProvider {
    type Session = PalabraSession;

    async fn create_session(&self) -> Result<Self::Session> {
        PalabraSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
