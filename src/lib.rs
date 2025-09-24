// Unimatrix - Modular Synthesizer
// Main library file that exposes all modules

pub mod audio;
pub mod midi;
pub mod ui;

// Re-export commonly used types
pub use audio::oscillator::Oscillator;
pub use audio::filter::Filter;
pub use audio::envelope::Envelope;

