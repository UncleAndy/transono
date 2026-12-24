//! [`SpeechmaticsProvider`] factory for realtime translation sessions.

use crate::core::{
    error::Result,
    provider::{AudioFormats, Provider},
};
use crate::providers::speechmatics::{SpeechmaticsConfig, SpeechmaticsSession};

/// [`Provider`] factory for Speechmatics realtime translation sessions.
pub struct SpeechmaticsProvider {
    config: SpeechmaticsConfig,
}

impl SpeechmaticsProvider {
    /// Wrap a Speechmatics config as a provider factory.
    pub fn new(config: SpeechmaticsConfig) -> Self {
        Self { config }
    }
}

#[async_trait::async_trait]
impl Provider for SpeechmaticsProvider {
    type Session = SpeechmaticsSession;

    async fn create_session(&self) -> Result<Self::Session> {
        SpeechmaticsSession::connect(&self.config).await
    }

    fn audio_formats(&self) -> AudioFormats {
        self.config.audio_formats()
    }
}
