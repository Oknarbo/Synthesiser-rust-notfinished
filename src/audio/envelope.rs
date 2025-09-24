// Envelope Generator module
// ADSR (Attack, Decay, Sustain, Release) envelope

#[derive(Debug, Clone)]
pub enum EnvelopeState {
    Attack,
    Decay,
    Sustain,
    Release,
    Idle,
}

#[derive(Debug, Clone)]
pub struct Envelope {
    attack_time: f32,
    decay_time: f32,
    sustain_level: f32,
    release_time: f32,
    sample_rate: f32,
    state: EnvelopeState,
    current_level: f32,
    target_level: f32,
    rate: f32,
}

impl Envelope {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            attack_time: 0.1,
            decay_time: 0.1,
            sustain_level: 0.7,
            release_time: 0.3,
            sample_rate,
            state: EnvelopeState::Idle,
            current_level: 0.0,
            target_level: 0.0,
            rate: 0.0,
        }
    }

    pub fn set_adsr(&mut self, attack: f32, decay: f32, sustain: f32, release: f32) {
        self.attack_time = attack;
        self.decay_time = decay;
        self.sustain_level = sustain;
        self.release_time = release;
    }

    pub fn note_on(&mut self) {
        self.state = EnvelopeState::Attack;
        self.target_level = 1.0;
        self.rate = 1.0 / (self.attack_time * self.sample_rate);
    }

    pub fn note_off(&mut self) {
        self.state = EnvelopeState::Release;
        self.target_level = 0.0;
        self.rate = 1.0 / (self.release_time * self.sample_rate);
    }

    pub fn process(&mut self) -> f32 {
        match self.state {
            EnvelopeState::Attack => {
                self.current_level += self.rate;
                if self.current_level >= 1.0 {
                    self.current_level = 1.0;
                    self.state = EnvelopeState::Decay;
                    self.target_level = self.sustain_level;
                    self.rate = (1.0 - self.sustain_level) / (self.decay_time * self.sample_rate);
                }
            }
            EnvelopeState::Decay => {
                self.current_level -= self.rate;
                if self.current_level <= self.sustain_level {
                    self.current_level = self.sustain_level;
                    self.state = EnvelopeState::Sustain;
                }
            }
            EnvelopeState::Sustain => {
                // Hold sustain level
            }
            EnvelopeState::Release => {
                self.current_level -= self.rate;
                if self.current_level <= 0.0 {
                    self.current_level = 0.0;
                    self.state = EnvelopeState::Idle;
                }
            }
            EnvelopeState::Idle => {
                // Do nothing
            }
        }

        self.current_level
    }

    pub fn is_active(&self) -> bool {
        !matches!(self.state, EnvelopeState::Idle)
    }

    pub fn get_current_level(&self) -> f32 {
        self.current_level
    }
}
