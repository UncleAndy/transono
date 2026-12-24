//! ElevenLabs Realtime Translation provider.
//!
//! Streams source audio to `/v1/translation/realtime` and receives translated
//! speech and transcripts. Audio is base64 PCM16; formats are configured via
//! `input_format`/`output_format` (defaults: `pcm_16000` → `pcm_24000`).

/// ElevenLabs connection configuration.
pub mod config;
/// ElevenLabs wire protocol.
pub mod protocol;
/// ElevenLabs provider factory.
pub mod provider;
/// ElevenLabs session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
