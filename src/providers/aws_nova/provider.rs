//! [`AwsNovaProvider`] factory for Nova Sonic translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::aws_nova::{AwsNovaConfig, AwsNovaSession};

/// [`Provider`] factory for AWS Nova Sonic speech-to-speech sessions.
pub struct AwsNovaProvider {
    config: AwsNovaConfig,
}

impl AwsNovaProvider {
    /// Wrap an AWS Nova config as a provider factory.
    pub fn new(config: AwsNovaConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for AwsNovaProvider {
    type Session = AwsNovaSession;

    async fn create_session(&self) -> Result<Self::Session> {
        AwsNovaSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
