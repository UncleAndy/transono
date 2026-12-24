//! Audio devices, buffers, encoding, and DSP pipelines.
//!
//! Hot paths should avoid allocation: prefer pooled frames/PCM and
//! slice-based processing. Device backends: [`cpal`], and `pipewire` on Linux.

/// Universal audio container and device layout.
#[allow(clippy::module_inception)]
pub mod audio;
/// High-level audio buffer management and lock-free queues.
pub mod audio_buffer;
/// Audio frame representation and constants.
pub mod frame;
/// Pre-allocated audio frame pool.
pub mod frame_pool;
/// Audio processing pipeline.
pub mod pipeline;
/// Generic audio processor traits.
pub mod processor;
/// Sample buffer abstractions.
pub mod sample_buffer;
// pub mod pcm_codec;
/// Audio encoder and decoder traits.
pub mod audio_encoder;
/// CPAL audio backend.
pub mod cpal;
/// Audio device abstractions and discovery.
pub mod device;
/// Diagnostic tools for audio processing.
pub mod diagnost;
/// Encoded audio data and format definitions.
pub mod encoded_audio;
/// Audio encoding and decoding implementations.
pub mod encoders;
/// Audio input device management.
pub mod input;
/// Target hardware buffer sizing for low-latency paths.
pub mod latency_config;
/// Audio output device management.
pub mod output;
/// Internal PCM audio representation (DSP).
pub mod pcm_audio;
/// Pool for reusing PCM audio buffers.
pub mod pcm_pool;
/// PipeWire audio backend. Linux only: the crate is not even a dependency
/// on other platforms (see Cargo.toml).
#[cfg(target_os = "linux")]
pub mod pipewire;
/// Planar sample buffer implementation.
pub mod planar_sample_buffer;
/// Collection of specific audio processors.
pub mod processors;
/// Lock-free SPSC audio channel built on `rtrb`.
pub mod rtrb_chan;

pub use audio::*;
pub use audio_buffer::*;
pub use cpal::output_cpal::AudioOutputCpal;
pub use frame::*;
pub use frame_pool::*;
pub use pipeline::*;
pub use planar_sample_buffer::*;
pub use processor::*;
pub use sample_buffer::*;
// pub use pcm_codec::*;
pub use audio_encoder::*;
pub use cpal::*;
pub use device::*;
pub use encoded_audio::*;
pub use input::*;
pub use output::*;
pub use pcm_audio::*;
pub use pcm_pool::*;
#[cfg(target_os = "linux")]
pub use pipewire::*;
