//! Concrete AI provider implementations.
//!
//! Application code should depend on [`crate::core::provider::Provider`]
//! and pick a backend from this module (OpenAI, Gemini Live, Palabra, xAI, Azure, Soniox, ElevenLabs, Speechmatics, AssemblyAI, Gladia, Inworld, AWS Nova Sonic).

pub mod assemblyai;
pub mod aws_nova;
pub mod azure;
pub mod elevenlabs;
pub mod gladia;
pub mod google;
pub mod inworld;
pub mod openai;
pub mod palabra;
pub mod soniox;
pub mod speechmatics;
pub mod xai;
