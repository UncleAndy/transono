//! AssemblyAI streaming transcription with LLM Gateway translation.
//!
//! Streams raw PCM16 audio to AssemblyAI's realtime WebSocket and receives
//! translated text via the configured `llm_gateway` translation prompt. Text
//! only: no audio synthesis.

/// AssemblyAI connection configuration.
pub mod config;
/// AssemblyAI wire protocol payloads.
pub mod protocol;
/// AssemblyAI provider factory.
pub mod provider;
/// AssemblyAI streaming translation session.
pub mod session;

pub use config::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
