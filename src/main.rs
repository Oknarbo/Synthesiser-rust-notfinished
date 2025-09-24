// Unimatrix - Modular Synthesizer
// Main entry point

use unimatrix::audio::AudioEngine;
use unimatrix::midi::MidiController;
use unimatrix::ui::SynthControls;
use unimatrix::midi::controller::MidiMessage;
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎹 Unimatrix Synthesizer Starting...");

    // Initialize audio engine
    let mut audio_engine = AudioEngine::new()?;
    println!("✅ Audio engine initialized");

    // Initialize synth controls
    let mut controls = SynthControls::new();
    println!("✅ Synth controls initialized");

    // Start audio engine
    audio_engine.start()?;
    println!("🎵 Audio engine started");

    // Try to initialize MIDI controller (optional)
    let mut midi_controller = match MidiController::new() {
        Ok(controller) => {
            println!("✅ MIDI controller initialized");
            Some(controller)
        }
        Err(_) => {
            println!("⚠️ No MIDI device found - running without MIDI");
            None
        }
    };

    if let Some(ref mut controller) = midi_controller {
        if let Err(_) = controller.start() {
            println!("⚠️ Failed to start MIDI controller");
        } else {
            println!("🎹 MIDI controller started");
        }
    }

    println!("\n🎹 Unimatrix is running! Press Ctrl+C to exit.");
    println!("🎵 Playing a test tone...");

    // Play a test chord for 2 seconds
    audio_engine.note_on(60, 261.63); // C4
    audio_engine.note_on(64, 329.63); // E4
    audio_engine.note_on(67, 392.00); // G4
    thread::sleep(Duration::from_secs(2));
    audio_engine.note_off(60);
    audio_engine.note_off(64);
    audio_engine.note_off(67);

    println!("🎵 Test tone finished. Synth is ready!");

    // Main loop - process MIDI messages if available
    loop {
        if let Some(ref mut controller) = midi_controller {
            if let Some(message) = controller.try_receive() {
                match message {
                MidiMessage::NoteOn { note, velocity: _ } => {
                    let frequency = midi_note_to_frequency(note);
                    audio_engine.note_on(note, frequency);
                    println!("🎵 Note ON: {} ({} Hz)", note, frequency);
                }
                MidiMessage::NoteOff { note } => {
                    audio_engine.note_off(note);
                    println!("🎵 Note OFF: {}", note);
                }
                    MidiMessage::ControlChange { controller, value } => {
                        handle_control_change(&mut controls, &audio_engine, controller, value);
                        
                        // Debug info za sve kontrolere
                        println!("🎛️ Control Change: CC{} = {} (normalized: {:.2})", 
                                controller, value, value as f32 / 127.0);
                    }
                }
            }
        }

        // Small delay to prevent high CPU usage
        thread::sleep(Duration::from_millis(1));
    }
}

fn midi_note_to_frequency(note: u8) -> f32 {
    // Convert MIDI note number to frequency
    // A4 (note 69) = 440 Hz
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

fn handle_control_change(controls: &mut SynthControls, audio_engine: &AudioEngine, controller: u8, value: u8) {
    let normalized_value = value as f32 / 127.0;

    // PRAVI MAPPING - koristimo CC brojeve koji rade
    match controller {
        13 => { // Knob 1 - Waveform
            let waveform = match (normalized_value * 4.0) as u8 {
                0 => unimatrix::audio::Waveform::Sine,
                1 => unimatrix::audio::Waveform::Saw,
                2 => unimatrix::audio::Waveform::Square,
                _ => unimatrix::audio::Waveform::Triangle,
            };
            println!("🎛️ CC13: Setting waveform to {:?}", waveform);
            controls.set_waveform(waveform.clone());
            audio_engine.set_waveform(waveform);
        }
        26 => { // Knob 2 - Filter resonance
            let resonance = normalized_value * 10.0; // 0.0 to 10.0 (pojačano!)
            controls.set_filter_resonance(resonance);
            audio_engine.set_filter_resonance(resonance);
            println!("🎛️ CC26: Filter Resonance: {:.2}", resonance);
        }
        28 => { // Knob 3 - Filter cutoff
            let cutoff = 20.0 + normalized_value * 1980.0;
            controls.set_filter_cutoff(cutoff);
            audio_engine.set_filter_cutoff(cutoff);
            println!("🎛️ CC28: Filter Cutoff: {:.0} Hz", cutoff);
        }
        30 => { // Knob 4 - Attack
            let attack = normalized_value * 5.0; // 0.0 to 5.0s (pojačano!)
            controls.attack = attack;
            audio_engine.set_adsr(attack, controls.decay, controls.sustain, controls.release);
            println!("🎛️ CC30: Attack: {:.2}s", attack);
        }
        29 => { // Knob 5 - Decay
            let decay = normalized_value * 5.0; // 0.0 to 5.0s (pojačano!)
            controls.decay = decay;
            audio_engine.set_adsr(controls.attack, decay, controls.sustain, controls.release);
            println!("🎛️ CC29: Decay: {:.2}s", decay);
        }
        27 => { // Knob 6 - Sustain
            let sustain = normalized_value;
            controls.sustain = sustain;
            audio_engine.set_adsr(controls.attack, controls.decay, sustain, controls.release);
            println!("🎛️ CC27: Sustain: {:.2}", sustain);
        }
        4 => { // Knob 7 - Release
            let release = normalized_value * 2.0;
            controls.release = release;
            audio_engine.set_adsr(controls.attack, controls.decay, controls.sustain, release);
            println!("🎛️ CC4: Release: {:.2}s", release);
        }
        _ => {
            // Ignoriraj ostale CC poruke
        }
    }
}