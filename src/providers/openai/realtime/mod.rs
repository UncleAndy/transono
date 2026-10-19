//! OpenAI Realtime API provider (bidirectional speech / tools).
//!
//! Wire format details live in `commands` / `events` / `protocol`.
//! Session orchestration is in [`RealtimeSession`].

/// Realtime API commands.
pub mod commands;
/// Realtime API configuration.
pub mod config;
/// Realtime API events.
pub mod events;
/// Realtime API protocol implementation.
pub mod protocol;
/// Realtime API provider implementation.
pub mod provider;
/// Realtime API session management.
pub mod session;

pub use commands::*;
pub use config::*;
pub use events::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
