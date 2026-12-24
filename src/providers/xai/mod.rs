//! xAI Grok Voice speech-to-speech translation provider.
//!
//! Uses the Grok Realtime WebSocket API with a prompt-driven interpreter
//! configuration. Audio is 24 kHz mono PCM16 base64 in both directions.

/// xAI Grok Voice connection configuration.
pub mod config;
/// xAI Grok Voice wire protocol.
pub mod protocol;
/// xAI Grok Voice provider factory.
pub mod provider;
/// xAI Grok Voice session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
