// Audio processing module
// Contains all audio synthesis components

pub mod oscillator;
pub mod filter;
pub mod envelope;
pub mod audio_engine;

// Re-export main audio types
pub use oscillator::{Oscillator, Waveform};
pub use filter::Filter;
pub use envelope::Envelope;
pub use audio_engine::AudioEngine;
