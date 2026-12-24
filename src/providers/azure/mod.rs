//! Azure Voice Live speech-to-speech provider.
//!
//! Uses the Voice Live Realtime WebSocket API with API key authentication.
//! Audio is 24 kHz mono PCM16 base64 in both directions; responses follow the
//! Azure OpenAI Realtime event shape.

/// Azure Voice Live connection configuration.
pub mod config;
/// Azure Voice Live wire protocol.
pub mod protocol;
/// Azure Voice Live provider factory.
pub mod provider;
/// Azure Voice Live session implementation.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
