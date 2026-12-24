//! AI provider factory and session spawning contracts.
//!
//! [`Provider`] is independent of any concrete transport or wire format;
//! implementations choose how to reach the remote backend.

use crate::audio::output::BoxSink;
use crate::audio::{Audio, EncodedAudioFormat, Pipelines};
use crate::core::error::{CoreError, Result};
use crate::core::session_event::SessionEvent;
use async_trait::async_trait;
use futures_util::stream::BoxStream;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;

/// Encoded audio formats expected by a provider session.
///
/// Capture audio is converted to [`input`](Self::input) before encoding toward
/// the provider; decoded provider audio arrives in [`output`](Self::output)
/// and is converted to the playback device format by the line. Most providers
/// use the same format in both directions, but some (for example Gemini Live)
/// require different sample rates on the input and output paths.
#[derive(Debug, Clone)]
pub struct AudioFormats {
    /// Format accepted by the provider on the capture path.
    pub input: EncodedAudioFormat,
    /// Format produced by the provider on the playback path.
    pub output: EncodedAudioFormat,
}

impl AudioFormats {
    /// Build a pair with explicit input and output formats.
    pub fn new(input: EncodedAudioFormat, output: EncodedAudioFormat) -> Self {
        Self { input, output }
    }

    /// Build a pair using the same format in both directions.
    pub fn symmetric(format: EncodedAudioFormat) -> Self {
        Self {
            input: format.clone(),
            output: format,
        }
    }
}

/// Running provider session that consumes capture and drives playback.
///
/// Implementations typically own a WebSocket (or similar) connection and
/// bridge encoded audio in both directions until `cancel` fires.
pub trait ProviderSession {
    /// Spawn the session on the Tokio runtime.
    ///
    /// Returns a join handle that yields the pipelines when the session ends
    /// so the caller can reclaim DSP state after stop.
    ///
    /// # Errors
    ///
    /// The join handle resolves to [`CoreError`] if the session fails
    /// (transport, protocol, or internal processing).
    fn spawn(
        self,
        capture_stream: BoxStream<'static, Audio>,
        playback_sink: BoxSink<'static, Audio, CoreError>,
        pipelines: Pipelines,
        cancel: CancellationToken,
        event_tx: Option<mpsc::UnboundedSender<SessionEvent>>,
    ) -> JoinHandle<Result<Pipelines>>;
}

/// Factory for provider sessions and the audio formats they expect.
///
/// Application code depends on this trait rather than a specific AI vendor.
/// Concrete backends live under [`crate::providers`].
///
/// # Examples
///
/// ```no_run
/// use transono::core::provider::Provider;
/// use transono::providers::openai::translation::{
///     OpenAITranslationConfig, OpenAITranslationProvider,
/// };
///
/// # async fn demo() -> transono::core::error::Result<()> {
/// let provider = OpenAITranslationProvider::new(OpenAITranslationConfig::from_env()?);
/// let _session = provider.create_session().await?;
/// # Ok(())
/// # }
/// ```
#[async_trait]
pub trait Provider {
    /// Session type produced by this provider.
    type Session: ProviderSession;

    /// Open a new realtime session with the remote backend.
    ///
    /// # Errors
    ///
    /// Returns transport/protocol errors if the connection or handshake fails.
    async fn create_session(&self) -> Result<Self::Session>;

    /// Encoded audio formats required by the remote session.
    ///
    /// Input and output may differ in sample rate, codec, or binary encoding.
    fn audio_formats(&self) -> AudioFormats;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::{AudioCodec, AudioContainer, BinaryEncoding, Endianness, PcmFormat};
    use symphonia::core::audio::{AudioSpec, Channels, Position};

    fn pcm16(rate: u32) -> EncodedAudioFormat {
        EncodedAudioFormat::new(
            AudioContainer::Raw,
            AudioCodec::Pcm(PcmFormat::I16(Endianness::Little)),
            BinaryEncoding::Base64,
            AudioSpec::new(rate, Channels::Positioned(Position::FRONT_CENTER)),
        )
    }

    #[test]
    fn audio_formats_preserve_distinct_input_and_output_rates() {
        let formats = AudioFormats::new(pcm16(16_000), pcm16(24_000));

        assert_eq!(formats.input.spec().rate(), 16_000);
        assert_eq!(formats.output.spec().rate(), 24_000);
    }
}
