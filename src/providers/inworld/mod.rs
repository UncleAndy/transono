//! Inworld Realtime voice provider.
//!
//! Uses the Inworld Realtime WebSocket API with a prompt-driven interpreter
//! configuration. Audio is 24 kHz mono PCM16 base64 in both directions.

/// Inworld connection configuration.
pub mod config;
/// Inworld wire protocol.
pub mod protocol;
/// Inworld provider factory.
pub mod provider;
/// Inworld session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
