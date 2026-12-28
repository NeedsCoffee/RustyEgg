//! Sound-chip register model shared by loader and game. One internal tick represents two microseconds.

use num_traits::ToPrimitive;
// Counter units are half a divider step, one per 500 kHz sample.
pub const CLOCK_HZ: u32 = 500_000;
/// Three tone dividers, a noise register and analogue filter history.
pub struct Chip {
    periods: [u16; 4],
    attenuation: [u8; 4],
    counters: [u16; 4],
    elapsed: u16,
    until_edge: u16,
    high: [bool; 4],
    feedback: u16,
    latch: usize,
    levels: [f32; 16],
    previous: f64,
    filtered: f64,
}

/// Look up a BBC pitch in the little-endian divisor table.
pub fn pitch_divider(pitch: u8) -> u16 {
    const TABLE: &[u8; 512] = include_bytes!("../assets/divisors.bin");
    u16::from_le_bytes(TABLE.as_chunks::<2>().0[usize::from(pitch)])
}

impl Chip {
    pub const CONTINUATION_DELAY: u32 = 25;

    /// Read the programmed divider or noise control for a voice in 0..4.
    pub const fn period(&self, voice: usize) -> u16 {
        self.periods[voice]
    }

    /// Read four-bit attenuation for a voice in 0..4.
    pub const fn attenuation(&self, voice: usize) -> u8 {
        self.attenuation[voice]
    }

    /// Encode the voice latch and low divider bits.
    pub const fn latch_pitch(voice: usize, divider: u16) -> u8 {
        0x80 | (voice.to_le_bytes()[0] * 32) | (divider.to_le_bytes()[0] & 15)
    }

    /// Encode the remaining high divider bits.
    pub const fn continue_pitch(divider: u16) -> u8 {
        (divider >> 4).to_le_bytes()[0]
    }

    /// Encode the voice volume latch and four-bit attenuation.
    pub const fn set_level(voice: usize, level: u8) -> u8 {
        0x90 | (voice.to_le_bytes()[0] * 32) | level
    }

    /// Initialise counters and the attenuation lookup table.
    pub fn new() -> Self {
        let mut levels = [0.; 16];
        let mut gain = 0.25f64;
        for level in &mut levels[..15] {
            *level = gain.to_f32().unwrap();
            gain *= 10f64.powf(-0.1);
        }
        Self {
            periods: [0; 4],
            attenuation: [15; 4],
            counters: [0; 4],
            elapsed: 0,
            until_edge: 0,
            high: [false; 4],
            feedback: 16384,
            latch: 0,
            levels,
            previous: 0.,
            filtered: 0.,
        }
    }

    /// Apply a latch or continuation byte using the previously selected register.
    pub fn write(&mut self, value: u8) {
        self.until_edge = 0;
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
    // Between divider edges the mix is constant. Settle elapsed time on
    // the next edge or register write, before advancing the current sample.
    /// Settle elapsed divider ticks and update noise feedback at the selected edge.
    fn advance_dividers(&mut self) -> f64 {
        let mut mix = 0f32;
        for i in 0..4 {
            self.counters[i] -= self.elapsed;
            if self.counters[i] == 0 {
                let period = if i == 3 {
                    match self.periods[i] & 3 {
                        3 => self.periods[2],
                        v => 16 << v,
                    }
                } else {
                    self.periods[i]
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
        self.elapsed = 0;
        self.until_edge = *self.counters.iter().min().unwrap();
        f64::from(mix)
    }
    // Preserve the exact filter and f32 accumulation order, even when
    // no divider changes during the rest of an output sample.
    /// Add count filtered ticks to the caller’s running sum in sample order.
    pub fn accumulate(&mut self, mut count: u32, sum: &mut f32) {
        while count > 0 {
            if self.until_edge == 0 {
                *sum += self.edge_sample();
                count -= 1;
                continue;
            }
            let run = self
                .until_edge
                .min(u16::try_from(count).unwrap_or(u16::MAX));
            self.elapsed += run;
            self.until_edge -= run;
            count -= u32::from(run);
            for _ in 0..run {
                *sum += self.filter(0.);
            }
        }
    }

    /// Advance exactly one internal clock tick.
    pub fn sample(&mut self) -> f32 {
        if self.until_edge == 0 {
            return self.edge_sample();
        }
        self.elapsed += 1;
        self.until_edge -= 1;
        self.filter(0.)
    }

    /// Recompute the instantaneous mix and next edge deadline.
    fn edge_sample(&mut self) -> f32 {
        let mix = self.advance_dividers();
        let delta = mix - self.previous;
        self.previous = mix;
        self.filter(delta)
    }

    /// Apply the coupling filter while retaining the original rounding order.
    fn filter(&mut self, delta: f64) -> f32 {
        // BBC output coupling capacitor, 10 kOhm and 4.7 uF.
        // Round the product separately before adding the input.
        let decay = (1. - 1. / 23500.) * self.filtered;
        self.filtered = delta + decay;
        self.filtered.to_f32().unwrap()
    }
    // Free-running dividers at the first sample of the autoboot buffer.
    /// Restore free-running phases at the start of the loader.
    pub fn loader_start() -> Self {
        let mut chip = Self::new();
        chip.periods = [239, 1009, 1008, 0];
        chip.counters = [2055, 2045, 2035, 19];
        chip.high[3] = true;
        chip.attenuation[0] = 2;
        chip.filtered = -0.042_301_453_478_017_795 / (1.0_f64 - 1.0 / 23500.).powi(298);
        chip
    }
    // Captured register values and free-running timer phases at the first &29DD.
    /// Restore the captured register and timer state at gameplay entry.
    pub fn gameplay_start() -> Self {
        const STATE: &[u8; 26] = include_bytes!("../assets/chip-state.bin");
        let mut chip = Self::new();
        let words = STATE.as_chunks::<2>().0;
        let [p0, p1, p2, p3, c0, c1, c2, c3, h0, h1, h2, h3, feedback] =
            std::array::from_fn(|i| u16::from_le_bytes(words[i]));
        chip.periods = [p0, p1, p2, p3];
        chip.counters = [c0, c1, c2, c3];
        chip.high = [h0, h1, h2, h3].map(|v| v != 0);
        chip.feedback = feedback;
        chip
    }
}
