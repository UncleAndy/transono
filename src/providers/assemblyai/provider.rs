//! [`AssemblyAiProvider`] factory for streaming translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::assemblyai::{AssemblyAiConfig, AssemblyAiSession};

/// [`Provider`] factory for AssemblyAI streaming translation sessions.
pub struct AssemblyAiProvider {
    config: AssemblyAiConfig,
}

impl AssemblyAiProvider {
    /// Wrap an AssemblyAI config as a provider factory.
    pub fn new(config: AssemblyAiConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for AssemblyAiProvider {
    type Session = AssemblyAiSession;

    async fn create_session(&self) -> Result<Self::Session> {
        AssemblyAiSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
