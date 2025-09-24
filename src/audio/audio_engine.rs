// Audio Engine module
// Main audio processing and output

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, Host, SampleFormat, SampleRate, Stream, StreamConfig};
use std::sync::{Arc, Mutex};

use crate::audio::{Oscillator, Filter, Envelope, Waveform};

#[derive(Debug, Clone)]
pub struct Voice {
    pub oscillator: Oscillator,
    pub envelope: Envelope,
    pub note: u8,
    pub active: bool,
}

impl Voice {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            oscillator: Oscillator::new(440.0, sample_rate),
            envelope: Envelope::new(sample_rate),
            note: 0,
            active: false,
        }
    }

    pub fn note_on(&mut self, note: u8, frequency: f32) {
        self.note = note;
        self.oscillator.set_frequency(frequency);
        self.envelope.note_on();
        self.active = true;
    }

    pub fn note_off(&mut self) {
        self.envelope.note_off();
    }

    pub fn is_active(&self) -> bool {
        self.active && self.envelope.is_active()
    }

    pub fn process(&mut self) -> f32 {
        if !self.is_active() {
            self.active = false;
            return 0.0;
        }

        let sample = self.oscillator.process();
        let enveloped = sample * self.envelope.process();
        enveloped
    }
}

pub struct AudioEngine {
    host: Host,
    device: Device,
    stream: Option<Stream>,
    sample_rate: f32,
    // Shared state for audio processing - polyphonic voices
    voices: Arc<Mutex<Vec<Voice>>>,
    filter: Arc<Mutex<Filter>>,
}

impl AudioEngine {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let host = cpal::default_host();
        let device = host.default_output_device()
            .ok_or("No output device available")?;

        let config = device.default_output_config()?;
        let sample_rate = config.sample_rate().0 as f32;

        // Create polyphonic voices (8 voices for chords)
        let mut voices = Vec::new();
        for _ in 0..8 {
            voices.push(Voice::new(sample_rate));
        }
        let voices = Arc::new(Mutex::new(voices));
        let filter = Arc::new(Mutex::new(Filter::new(sample_rate)));

        Ok(Self {
            host,
            device,
            stream: None,
            sample_rate,
            voices,
            filter,
        })
    }

    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let config = self.device.default_output_config()?;
        let sample_rate = config.sample_rate().0 as f32;

        // Clone shared state
        let voices = Arc::clone(&self.voices);
        let filter = Arc::clone(&self.filter);

        let stream = match config.sample_format() {
            SampleFormat::F32 => {
                self.device.build_output_stream(
                    &StreamConfig {
                        channels: 2,
                        sample_rate: SampleRate(sample_rate as u32),
                        buffer_size: cpal::BufferSize::Fixed(512),
                    },
                    move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
                        Self::audio_callback(data, &voices, &filter);
                    },
                    |err| eprintln!("Audio stream error: {}", err),
                    None,
                )?
            }
            _ => return Err("Unsupported sample format".into()),
        };

        self.stream = Some(stream);
        self.stream.as_ref().unwrap().play()?;

        Ok(())
    }

    fn audio_callback(
        data: &mut [f32],
        voices: &Arc<Mutex<Vec<Voice>>>,
        filter: &Arc<Mutex<Filter>>,
    ) {
        // Lock once per buffer, not per frame
        let mut voices_guard = voices.lock().unwrap();
        let mut filt = filter.lock().unwrap();

        for frame in data.chunks_mut(2) {
            let mut mixed_sample = 0.0;
            
            // Process only active voices
            for voice in voices_guard.iter_mut() {
                if voice.is_active() {
                    let sample = voice.process();
                    mixed_sample += sample;
                }
            }

            // Apply filter to mixed signal
            let filtered = filt.process(mixed_sample);

            // Stereo output
            frame[0] = filtered;
            frame[1] = filtered;
        }
    }

    pub fn note_on(&self, note: u8, frequency: f32) {
        if let Ok(mut voices) = self.voices.lock() {
            // Find free voice or steal oldest
            let mut voice_index = 0;
            let mut oldest_time = f32::MAX;
            
            for (i, voice) in voices.iter().enumerate() {
                if !voice.is_active() {
                    voice_index = i;
                    break;
                }
                // Find oldest active voice for stealing
                if voice.active && voice.envelope.get_current_level() < oldest_time {
                    oldest_time = voice.envelope.get_current_level();
                    voice_index = i;
                }
            }
            
            if let Some(voice) = voices.get_mut(voice_index) {
                voice.note_on(note, frequency);
            }
        }
    }

    pub fn note_off(&self, note: u8) {
        if let Ok(mut voices) = self.voices.lock() {
            for voice in voices.iter_mut() {
                if voice.note == note && voice.is_active() {
                    voice.note_off();
                }
            }
        }
    }

    pub fn set_waveform(&self, waveform: Waveform) {
        if let Ok(mut voices) = self.voices.lock() {
            for voice in voices.iter_mut() {
                voice.oscillator.set_waveform(waveform.clone());
            }
        }
    }

    // Store current waveform for new voices
    pub fn set_global_waveform(&mut self, waveform: Waveform) {
        // This will be used for new voices
        // For now, just update existing voices
        if let Ok(mut voices) = self.voices.lock() {
            for voice in voices.iter_mut() {
                voice.oscillator.set_waveform(waveform.clone());
            }
        }
    }

    pub fn set_filter_cutoff(&self, cutoff: f32) {
        if let Ok(mut filter) = self.filter.lock() {
            filter.set_cutoff(cutoff);
        }
    }

    pub fn set_filter_resonance(&self, resonance: f32) {
        if let Ok(mut filter) = self.filter.lock() {
            filter.set_resonance(resonance);
        }
    }

    pub fn set_adsr(&self, attack: f32, decay: f32, sustain: f32, release: f32) {
        if let Ok(mut voices) = self.voices.lock() {
            for voice in voices.iter_mut() {
                voice.envelope.set_adsr(attack, decay, sustain, release);
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(stream) = self.stream.take() {
            drop(stream);
        }
    }
}
