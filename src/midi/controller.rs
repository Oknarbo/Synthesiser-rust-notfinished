// MIDI Controller module
// Handles MIDI input and converts to synth parameters

use midir::{MidiInput, MidiInputPort};
use std::sync::mpsc;

#[derive(Debug, Clone)]
pub enum MidiMessage {
    NoteOn { note: u8, velocity: u8 },
    NoteOff { note: u8 },
    ControlChange { controller: u8, value: u8 },
}

pub struct MidiController {
    _input: MidiInput,
    _port: MidiInputPort,
    _connection: Option<midir::MidiInputConnection<()>>,
    sender: mpsc::Sender<MidiMessage>,
    receiver: mpsc::Receiver<MidiMessage>,
}

impl MidiController {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let input = MidiInput::new("Unimatrix MIDI Input")?;
        let ports = input.ports();
        
        println!("🔍 Available MIDI devices:");
        for (i, port) in ports.iter().enumerate() {
            if let Ok(name) = input.port_name(port) {
                println!("  {}: {}", i, name);
            }
        }
        
        if ports.is_empty() {
            return Err("No MIDI input devices found".into());
        }

        let port = ports[0].clone();
        let (sender, receiver) = mpsc::channel();

        Ok(Self {
            _input: input,
            _port: port,
            _connection: None,
            sender,
            receiver,
        })
    }

    pub fn start(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let input = MidiInput::new("Unimatrix MIDI Input")?;
        let sender = self.sender.clone();
        let port = self._port.clone();

        let connection = input.connect(
            &port,
            "unimatrix-midi",
            move |_timestamp, message, _| {
                if let Some(msg) = Self::parse_midi_message(message) {
                    let _ = sender.send(msg);
                }
            },
            (),
        )?;

        self._connection = Some(connection);
        Ok(())
    }

    fn parse_midi_message(data: &[u8]) -> Option<MidiMessage> {
        if data.is_empty() {
            return None;
        }

        match data[0] & 0xF0 {
            0x90 => { // Note On
                if data.len() >= 3 && data[2] > 0 {
                    Some(MidiMessage::NoteOn {
                        note: data[1],
                        velocity: data[2],
                    })
                } else {
                    Some(MidiMessage::NoteOff { note: data[1] })
                }
            }
            0x80 => { // Note Off
                Some(MidiMessage::NoteOff { note: data[1] })
            }
            0xB0 => { // Control Change
                if data.len() >= 3 {
                    Some(MidiMessage::ControlChange {
                        controller: data[1],
                        value: data[2],
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn try_receive(&self) -> Option<MidiMessage> {
        self.receiver.try_recv().ok()
    }

    pub fn receive(&self) -> MidiMessage {
        self.receiver.recv().unwrap_or_else(|_| {
            MidiMessage::NoteOff { note: 0 }
        })
    }
}
