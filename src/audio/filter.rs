// Filter module
// Basic low-pass filter implementation

#[derive(Debug, Clone)]
pub struct Filter {
    cutoff: f32,
    resonance: f32,
    sample_rate: f32,
    // State variables for filter
    x1: f32,
    x2: f32,
    y1: f32,
    y2: f32,
}

impl Filter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            cutoff: 1000.0,
            resonance: 0.0,
            sample_rate,
            x1: 0.0,
            x2: 0.0,
            y1: 0.0,
            y2: 0.0,
        }
    }

    pub fn set_cutoff(&mut self, cutoff: f32) {
        self.cutoff = cutoff.max(20.0).min(self.sample_rate * 0.5);
    }

    pub fn set_resonance(&mut self, resonance: f32) {
        self.resonance = resonance.max(0.0).min(1.0);
    }

    pub fn process(&mut self, input: f32) -> f32 {
        // Simple 2-pole low-pass filter
        let omega = 2.0 * std::f32::consts::PI * self.cutoff / self.sample_rate;
        let cos_omega = omega.cos();
        let sin_omega = omega.sin();
        let alpha = sin_omega / (2.0 * (1.0 + self.resonance));

        let b0 = (1.0 - cos_omega) / 2.0;
        let b1 = 1.0 - cos_omega;
        let b2 = (1.0 - cos_omega) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_omega;
        let a2 = 1.0 - alpha;

        let output = (b0 * input + b1 * self.x1 + b2 * self.x2 - a1 * self.y1 - a2 * self.y2) / a0;

        // Update state
        self.x2 = self.x1;
        self.x1 = input;
        self.y2 = self.y1;
        self.y1 = output;

        output
    }
}


