// Synth Controls module
// Handles user input and parameter control

use crate::audio::{Oscillator, Filter, Envelope, Waveform};

#[derive(Debug, Clone)]
pub struct SynthControls {
    pub frequency: f32,
    pub waveform: Waveform,
    pub filter_cutoff: f32,
    pub filter_resonance: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub volume: f32,
}

impl SynthControls {
    pub fn new() -> Self {
        Self {
            frequency: 440.0,
            waveform: Waveform::Sine,
            filter_cutoff: 1000.0,
            filter_resonance: 0.0,
            attack: 0.1,
            decay: 0.1,
            sustain: 0.7,
            release: 0.3,
            volume: 0.5,
        }
    }

    pub fn set_frequency(&mut self, frequency: f32) {
        self.frequency = frequency.max(20.0).min(20000.0);
    }

    pub fn set_waveform(&mut self, waveform: Waveform) {
        self.waveform = waveform;
    }

    pub fn set_filter_cutoff(&mut self, cutoff: f32) {
        self.filter_cutoff = cutoff.max(20.0).min(20000.0);
    }

    pub fn set_filter_resonance(&mut self, resonance: f32) {
        self.filter_resonance = resonance.max(0.0).min(1.0);
    }

    pub fn set_adsr(&mut self, attack: f32, decay: f32, sustain: f32, release: f32) {
        self.attack = attack.max(0.0);
        self.decay = decay.max(0.0);
        self.sustain = sustain.max(0.0).min(1.0);
        self.release = release.max(0.0);
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.max(0.0).min(1.0);
    }

    pub fn apply_to_oscillator(&self, oscillator: &mut Oscillator) {
        oscillator.set_frequency(self.frequency);
        oscillator.set_waveform(self.waveform.clone());
    }

    pub fn apply_to_filter(&self, filter: &mut Filter) {
        filter.set_cutoff(self.filter_cutoff);
        filter.set_resonance(self.filter_resonance);
    }

    pub fn apply_to_envelope(&self, envelope: &mut Envelope) {
        envelope.set_adsr(self.attack, self.decay, self.sustain, self.release);
    }
}


