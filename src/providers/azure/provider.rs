//! [`AzureProvider`] factory for Azure Voice Live translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::azure::{AzureConfig, AzureSession};

/// [`Provider`] factory for Azure Voice Live speech-to-speech sessions.
pub struct AzureProvider {
    config: AzureConfig,
}

impl AzureProvider {
    /// Wrap an Azure config as a provider factory.
    pub fn new(config: AzureConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for AzureProvider {
    type Session = AzureSession;

    async fn create_session(&self) -> Result<Self::Session> {
        AzureSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
