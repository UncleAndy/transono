//! AWS Nova Sonic speech-to-speech provider.
//!
//! Uses Bedrock `InvokeModelWithBidirectionalStream` over HTTP/2 with signed
//! Amazon Event Stream frames (SigV4). Input and output audio are 16 kHz /
//! 24 kHz mono PCM16 base64; prompts are driven by a system instruction.

/// AWS Nova Sonic configuration.
pub mod config;
/// Amazon Event Stream framing and event signing.
pub mod eventstream;
/// Nova Sonic event payload builders and response parsing.
pub mod protocol;
/// Nova Sonic provider factory.
pub mod provider;
/// Nova Sonic session implementation.
pub mod session;
/// SigV4 request signing.
pub mod sigv4;

pub use config::*;
pub use eventstream::*;
pub use protocol::*;
pub use provider::*;
pub use session::*;
pub use sigv4::*;
