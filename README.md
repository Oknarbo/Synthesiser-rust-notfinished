# Unimatrix - Modular Synthesizer

**⚠️ WARNING: This project is currently in active development and not ready for production use.**

A modular synthesizer built in Rust with real-time audio processing, MIDI controller support, and customizable synthesis parameters.

## 🚧 Development Status

This project is in **early development phase**. Current features are experimental and may not work as expected. Use at your own risk.

## 🎹 Features (Planned/Partial)

### Audio Engine
- **Real-time audio processing** using CPAL
- **Multiple waveforms** (Sine, Saw, Square, Triangle)
- **ADSR envelope** control
- **Filter system** with cutoff and resonance
- **Polyphonic synthesis** support

### MIDI Support
- **MIDI controller integration** via midir
- **Real-time parameter control** via CC messages
- **Note on/off handling**
- **Control change mapping**

### User Interface
- **Command-line interface** (current)
- **Real-time parameter display**
- **MIDI mapping visualization**
- **Audio level monitoring**

## 🛠️ Technology Stack

- **Rust** - Core language
- **CPAL** - Cross-platform audio I/O
- **midir** - MIDI input/output
- **rodio** - Audio playback
- **hound** - Audio file I/O

## 📋 Prerequisites

- **Rust** 1.70+ (stable)
- **Audio drivers** (ASIO recommended for Windows)
- **MIDI controller** (optional, for real-time control)

## 🚀 Installation

### 1. Clone the Repository
```bash
git clone <repository-url>
cd unimatrix
```

### 2. Install Dependencies
```bash
cargo build
```

### 3. Run the Synthesizer
```bash
cargo run
```

### 4. Run MIDI Test (Optional)
```bash
cargo run --bin test_midi
```

## 🎛️ MIDI Controller Mapping

Current CC mappings (subject to change):
- **CC13** - Waveform selection
- **CC26** - Filter resonance
- **CC28** - Filter cutoff
- **CC30** - Attack time
- **CC29** - Decay time
- **CC27** - Sustain level
- **CC4** - Release time

## 📁 Project Structure

```
unimatrix/
├── src/
│   ├── main.rs              # Main entry point
│   ├── lib.rs               # Library interface
│   ├── audio/               # Audio engine modules
│   │   ├── mod.rs
│   │   ├── audio_engine.rs  # Core audio processing
│   │   ├── oscillator.rs    # Waveform generation
│   │   ├── envelope.rs      # ADSR envelope
│   │   └── filter.rs        # Audio filtering
│   ├── midi/                # MIDI handling
│   │   ├── mod.rs
│   │   └── controller.rs    # MIDI controller
│   ├── ui/                  # User interface
│   │   ├── mod.rs
│   │   └── controls.rs      # Parameter controls
│   └── test_midi.rs         # MIDI test binary
├── Cargo.toml               # Dependencies
└── README.md                # This file
```

## 🎵 Usage

### Basic Operation
1. **Start the synthesizer**: `cargo run`
2. **Connect MIDI controller** (optional)
3. **Play notes** via MIDI or programmatically
4. **Adjust parameters** via MIDI CC or code

### MIDI Controller Setup
1. **Connect your MIDI controller**
2. **Run the synthesizer**
3. **Use CC knobs** to control parameters
4. **Play notes** on your controller

### Programmatic Control
```rust
// Example: Play a chord
audio_engine.note_on(60, 261.63); // C4
audio_engine.note_on(64, 329.63); // E4
audio_engine.note_on(67, 392.00); // G4
```

## 🐛 Known Issues

- **Audio latency** may be high on some systems
- **MIDI detection** may not work on all controllers
- **Parameter ranges** are not fully optimized
- **Error handling** needs improvement
- **Documentation** is incomplete

## 🔧 Development

### Adding New Features
1. **Audio modules**: Add to `src/audio/`
2. **MIDI handling**: Extend `src/midi/`
3. **UI components**: Add to `src/ui/`
4. **Tests**: Add to appropriate modules

### Building for Release
```bash
cargo build --release
```

### Running Tests
```bash
cargo test
```

## 🚨 Important Notes

### Development Warnings
- **This is experimental software**
- **Audio drivers may conflict**
- **MIDI controllers may not be detected**
- **Performance is not optimized**
- **Use at your own risk**

### System Requirements
- **Windows**: ASIO drivers recommended
- **macOS**: Core Audio should work
- **Linux**: ALSA/PulseAudio support

## 📞 Support

### Getting Help
- **Check issues** for known problems
- **Test on different systems**
- **Report bugs** with system details
- **Contribute improvements**

### Contributing
- **Fork the repository**
- **Create feature branches**
- **Add tests for new features**
- **Submit pull requests**

## 📄 License

MIT License - feel free to use and modify.

## 🎯 Roadmap

### Phase 1 (Current)
- [x] Basic audio engine
- [x] MIDI input handling
- [x] Simple synthesis
- [ ] Parameter optimization

### Phase 2 (Planned)
- [ ] GUI interface
- [ ] Preset system
- [ ] Audio effects
- [ ] File I/O

### Phase 3 (Future)
- [ ] Plugin system
- [ ] Multi-timbral support
- [ ] Advanced modulation
- [ ] Performance optimization

---

**⚠️ Remember: This project is in active development. Features may change or break between versions.**

**Made with ❤️ and Rust for the audio community**
