//! Audio graph and routing runtime.
//!
//! Provides components for mixing, splitting, and linking audio streams
//! in a flexible processing graph.

/// Components for linking audio processing nodes.
pub mod link;
/// Mixer for combining multiple audio inputs.
pub mod mixer;
/// Input port for audio data in the graph.
pub mod receiver_port;
/// rtrb-backed ports (SPSC lock-free) for the graph.
pub mod rtrb_ports;
/// Output port for audio data in the graph.
pub mod sender_port;
/// Splitter for distributing audio to multiple outputs.
pub mod splitter;

pub use link::*;
pub use mixer::*;
pub use receiver_port::*;
#[allow(unused_imports)]
pub use rtrb_ports::*;
pub use sender_port::*;
#[allow(unused_imports)]
pub use splitter::*;

#[cfg(test)]
pub mod integration_tests;
#[cfg(test)]
pub mod integration_tests_timed;
