//! [`GladiaProvider`] factory for Gladia Live translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::gladia::{GladiaConfig, GladiaSession};

/// [`Provider`] factory for Gladia Live translation sessions.
pub struct GladiaProvider {
    config: GladiaConfig,
}

impl GladiaProvider {
    /// Wrap a Gladia config as a provider factory.
    pub fn new(config: GladiaConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for GladiaProvider {
    type Session = GladiaSession;

    async fn create_session(&self) -> Result<Self::Session> {
        GladiaSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
