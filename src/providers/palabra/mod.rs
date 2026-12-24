//! Palabra real-time speech-to-speech translation provider.
//!
//! Uses the Palabra WebSocket streaming API: JSON control messages plus
//! base64 PCM audio chunks. Source audio is resampled to the configured input
//! rate; translated speech is returned as 24 kHz mono PCM16.

/// Palabra connection configuration.
pub mod config;
/// Palabra wire protocol.
pub mod protocol;
/// Palabra provider factory.
pub mod provider;
/// Palabra session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
