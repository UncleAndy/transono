//! Soniox real-time speech-to-speech translation provider.
//!
//! Composes the Soniox STT translation WebSocket (binary PCM16 input, token
//! stream with original/translation tokens) with the Soniox TTS WebSocket
//! (translated text chunks in, base64 PCM16 audio out).

/// Soniox connection configuration.
pub mod config;
/// Soniox wire protocol payloads and helpers.
pub mod protocol;
/// Soniox provider factory.
pub mod provider;
/// Soniox composed STT+TTS translation session.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
