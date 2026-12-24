//! Gemini Live API speech-translation sessions.
//!
//! Uses the `BidiGenerateContent` WebSocket endpoint with a translation
//! configuration. Input audio is 16 kHz PCM16 base64; translated output audio
//! is 24 kHz PCM16 base64.

/// Gemini Live connection configuration.
pub mod config;
/// Gemini Live wire protocol.
pub mod protocol;
/// Gemini Live provider factory.
pub mod provider;
/// Gemini Live session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
