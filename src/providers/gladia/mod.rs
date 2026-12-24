//! Gladia Live speech-to-text translation provider.
//!
//! Gladia sessions are created with `POST /v2/live` (API key in
//! `x-gladia-key`) which returns a temporary WebSocket URL. Audio is streamed
//! as raw PCM16 binary frames; translated text arrives as `translation`
//! events. Text only: no audio synthesis.

/// Gladia connection and session-init configuration.
pub mod config;
/// Gladia JSON payloads and event decoding.
pub mod protocol;
/// Gladia provider factory.
pub mod provider;
/// Gladia live translation session.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
