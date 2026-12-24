//! Speechmatics realtime speech-to-text translation provider.
//!
//! Streams raw PCM16 audio as binary WebSocket frames and returns translated
//! text events. Speechmatics does not synthesize speech, so this provider is
//! text-only; pair it with a TTS provider for spoken output.

/// Speechmatics connection configuration.
pub mod config;
/// Speechmatics wire protocol payloads.
pub mod protocol;
/// Speechmatics provider factory.
pub mod provider;
/// Speechmatics realtime translation session.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
