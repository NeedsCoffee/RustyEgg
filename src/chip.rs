// Counter units are half a divider step, one per 500 kHz sample.
pub struct Chip {
    pub periods: [u16; 4],
    pub attenuation: [u8; 4],
    counters: [u16; 4],
    high: [bool; 4],
    feedback: u16,
    latch: usize,
    levels: [f32; 16],
    previous: f64,
    filtered: f64,
}
impl Chip {
    pub fn new() -> Self {
        let mut levels = [0.; 16];
        let mut gain = 0.25f64;
        for level in &mut levels[..15] {
            *level = gain as f32;
            gain *= 10f64.powf(-0.1);
        }
        Self {
            periods: [0; 4],
            attenuation: [15; 4],
            counters: [0; 4],
            high: [false; 4],
            feedback: 16384,
            latch: 0,
            levels,
            previous: 0.,
            filtered: 0.,
        }
    }
    pub fn write(&mut self, value: u8) {
        if value & 128 != 0 {
            self.latch = ((value >> 4) & 7) as usize;
        }
        let i = self.latch / 2;
        if self.latch & 1 != 0 {
            self.attenuation[i] = value & 15;
        } else if i == 3 {
            self.periods[3] = u16::from(value & 7);
            self.feedback = 16384;
        } else if value & 128 != 0 {
            self.periods[i] = (self.periods[i] & 0x3f0) | u16::from(value & 15);
        } else {
            self.periods[i] = (self.periods[i] & 15) | (u16::from(value & 63) << 4);
        }
    }
    pub fn sample(&mut self) -> f32 {
        let mut mix = 0f32;
        for i in 0..4 {
            if self.counters[i] == 0 {
                let period = if i != 3 {
                    self.periods[i]
                } else {
                    match self.periods[i] & 3 {
                        3 => self.periods[2],
                        v => 16 << v,
                    }
                };
                self.counters[i] = if period == 0 { 2047 } else { period * 2 - 1 };
                self.high[i] = !self.high[i];
                if i == 3 && self.high[i] {
                    let taps = if self.periods[3] & 4 != 0 {
                        self.feedback ^ (self.feedback >> 1)
                    } else {
                        self.feedback
                    };
                    self.feedback = (self.feedback >> 1) | ((taps & 1) << 14);
                }
            } else {
                self.counters[i] -= 1;
            }
            let active = if i == 3 {
                self.feedback & 1 != 0
            } else {
                self.high[i]
            };
            if active {
                mix += self.levels[self.attenuation[i] as usize];
            }
        }
        // BBC output coupling capacitor, 10 kOhm and 4.7 uF.
        self.filtered = f64::from(mix) - self.previous + (1. - 1. / 23500.) * self.filtered;
        self.previous = f64::from(mix);
        self.filtered as f32
    }
    // Captured register values and free-running timer phases at the first &29DD.
    pub fn gameplay_start() -> Self {
        let mut chip = Self::new();
        let state = include_bytes!("../assets/chip-state.bin")
            .as_chunks::<2>()
            .0
            .iter()
            .map(|b| u16::from_le_bytes(*b))
            .collect::<Vec<_>>();
        chip.periods.copy_from_slice(&state[..4]);
        chip.counters.copy_from_slice(&state[4..8]);
        chip.high = std::array::from_fn(|i| state[8 + i] != 0);
        chip.feedback = state[12];
        chip
    }
}
