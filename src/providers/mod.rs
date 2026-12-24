//! Concrete AI provider implementations.
//!
//! Application code should depend on [`crate::core::provider::Provider`]
//! and pick a backend from this module (OpenAI, Gemini Live, Palabra, xAI, Azure, Soniox, ElevenLabs).

pub mod azure;
pub mod elevenlabs;
pub mod google;
pub mod openai;
pub mod palabra;
pub mod soniox;
pub mod xai;
