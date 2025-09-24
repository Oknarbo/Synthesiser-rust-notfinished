// Test MIDI input bez audio
use midir::{MidiInput, MidiInputPort};
use std::thread;
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🎹 MIDI Test - samo input, bez audio");
    
    let input = MidiInput::new("MIDI Test")?;
    let ports = input.ports();
    
    println!("🔍 Available MIDI devices:");
    for (i, port) in ports.iter().enumerate() {
        if let Ok(name) = input.port_name(port) {
            println!("  {}: {}", i, name);
        }
    }
    
    if ports.is_empty() {
        println!("❌ No MIDI devices found");
        return Ok(());
    }

    let port = ports[0].clone();
    let connection = input.connect(
        &port,
        "midi-test",
        move |_timestamp, message, _| {
            if message.len() >= 2 {
                match message[0] & 0xF0 {
                    0x90 => { // Note On
                        if message.len() >= 3 && message[2] > 0 {
                            println!("🎵 Note ON: {} (velocity: {})", message[1], message[2]);
                        } else {
                            println!("🎵 Note OFF: {}", message[1]);
                        }
                    }
                    0x80 => { // Note Off
                        println!("🎵 Note OFF: {}", message[1]);
                    }
                    0xB0 => { // Control Change
                        if message.len() >= 3 {
                            println!("🎛️ CC{}: {}", message[1], message[2]);
                        }
                    }
                    _ => {
                        // Other messages
                    }
                }
            }
        },
        (),
    )?;

    println!("✅ MIDI connected! Okretaj knobove i sviraj tipke...");
    println!("Press Ctrl+C to exit");
    
    // Keep running
    loop {
        thread::sleep(Duration::from_millis(100));
    }
}


