//! Concrete AI provider implementations.
//!
//! Application code should depend on [`crate::core::provider::Provider`]
//! and pick a backend from this module (OpenAI, Gemini Live, Palabra, xAI).

pub mod google;
pub mod openai;
pub mod palabra;
pub mod xai;
