//! [`InworldProvider`] factory for Inworld Realtime translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::inworld::{InworldConfig, InworldSession};

/// [`Provider`] factory for Inworld Realtime voice sessions.
pub struct InworldProvider {
    config: InworldConfig,
}

impl InworldProvider {
    /// Wrap an Inworld config as a provider factory.
    pub fn new(config: InworldConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for InworldProvider {
    type Session = InworldSession;

    async fn create_session(&self) -> Result<Self::Session> {
        InworldSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
