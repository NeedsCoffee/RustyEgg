//! Loader register events drive the shared chip before the gameplay mixer takes over.

use num_traits::ToPrimitive;
// CHUCKIE lines 50-70, 580-590, 640 and 680-700. The first envelope
// falls for 64 steps and repeats. The second rises every fifth IRQ.
use crate::chip::{CLOCK_HZ, Chip};
pub const SAMPLE_HZ: u32 = 24_000;

/// Expand loader sound commands into clock-indexed chip writes.
fn commands() -> Vec<(u32, u8)> {
    let mut writes = Vec::with_capacity(2871);
    writes.push((146_143, 0x9f)); // End the MOS boot beep.
    // Pitch steps consumed before each SOUND command replaces the envelope.
    // Exclusive step end, first IRQ, initial pitch, noise timestamp.
    let segments: [(usize, u32, u8, Option<u32>); 16] = [
        (200, 162, 80, None),
        (238, 1156, 230, Some(5_781_671)),
        (275, 1193, 210, Some(5_966_643)),
        (312, 1229, 190, Some(6_146_652)),
        (389, 1265, 170, Some(6_326_628)),
        (487, 1343, 230, Some(6_716_643)),
        (586, 1442, 120, Some(7_211_678)),
        (685, 1542, 120, Some(7_711_625)),
        (784, 1642, 120, Some(8_211_609)),
        (883, 1742, 120, Some(8_711_615)),
        (982, 1842, 120, Some(9_211_590)),
        (1081, 1942, 120, Some(9_711_680)),
        (1180, 2042, 120, Some(10_211_609)),
        (1279, 2142, 120, Some(10_711_608)),
        (1378, 2242, 120, Some(11_211_626)),
        (1426, 2342, 120, Some(11_711_617)),
    ];
    let timings = include_bytes!("../../assets/loader-irq.bin");
    let mut start = 0;
    for (note, (end, irq, pitch, noise)) in segments.into_iter().enumerate() {
        let delays = &timings[start..end];
        start = end;
        for (step, &delay) in delays.iter().enumerate() {
            let n = u32::try_from(step.saturating_sub(1)).unwrap();
            let (tick, key) = if note == 0 {
                (irq + n * 5, pitch.wrapping_add(u8::try_from(step).unwrap()))
            } else {
                (
                    irq + n + 2 * (n / 64),
                    pitch - if step == 0 { 0 } else { 1 + (n % 64) as u8 },
                )
            };
            // Measured MOS service latency within each IRQ, in 500 kHz clocks.
            let at = tick * u32::try_from(crate::audio::SERVICE).unwrap()
                + if step == 1 { 1400 } else { 1170 }
                + u32::from(delay);
            let divider = crate::chip::pitch_divider(key) - 2;
            writes.push((at, Chip::latch_pitch(2, divider)));
            writes.push((at + Chip::CONTINUATION_DELAY, Chip::continue_pitch(divider)));
            match (note, step) {
                (0, 1) => writes.extend([(811_554, 0xf3), (811_660, 0xe7)]),
                (1, 0) => writes.push((5_781_416, 0xde)),
                (_, 1) => {
                    if let Some(clock) = noise {
                        writes.push((
                            clock,
                            Chip::set_level(3, u8::try_from(note.saturating_sub(6)).unwrap()),
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    debug_assert!(writes.windows(2).all(|w| w[0].0 < w[1].0));
    writes
}

/// Forward-only source with one retained signed sample for rate conversion.
pub struct LoaderAudio {
    chip: Chip,
    writes: std::iter::Peekable<std::vec::IntoIter<(u32, u8)>>,
    clock: u32,
    phase: u32,
    produced: usize,
    last: i8,
}
impl LoaderAudio {
    /// Start at the boot beep with a fresh write schedule.
    pub fn new() -> Self {
        Self {
            chip: Chip::loader_start(),
            writes: commands().into_iter().peekable(),
            clock: 0,
            phase: 0,
            produced: 0,
            last: 0,
        }
    }
    // The device can repeat or skip 24 kHz samples. Clock the chip once per source sample.
    /// Read a nondecreasing source index, repeating or advancing as needed.
    pub fn sample_at(&mut self, index: usize) -> i8 {
        while self.produced <= index {
            self.last = self.next();
            self.produced += 1;
        }
        self.last
    }

    /// Apply writes before their chip ticks and quantise the average to signed 8-bit audio.
    fn next(&mut self) -> i8 {
        let mut sum = 0.;
        let mut count = 0;
        while self.phase < CLOCK_HZ {
            while let Some((_, byte)) = self.writes.next_if(|w| w.0 == self.clock) {
                self.chip.write(byte);
            }
            sum += f64::from(self.chip.sample());
            count += 1;
            self.clock += 1;
            self.phase += SAMPLE_HZ;
        }
        self.phase -= CLOCK_HZ;
        (127. * sum / f64::from(count) + 0.5)
            .floor()
            .clamp(-127., 127.)
            .to_i8()
            .unwrap()
    }
}
