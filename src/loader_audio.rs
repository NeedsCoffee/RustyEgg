// CHUCKIE lines 50-70, 580-590, 640 and 680-700. The first envelope
// falls for 64 steps and repeats. The second rises every fifth IRQ.
use crate::chip::{CLOCK_HZ, Chip};
pub const SAMPLE_HZ: u32 = 24_000;

fn commands() -> Vec<(u32, u8)> {
    let mut writes = Vec::with_capacity(2871);
    writes.push((146143, 0x9f)); // End the MOS boot beep.
    // Pitch steps consumed before each SOUND command replaces the envelope.
    // Exclusive step end, first IRQ, initial pitch, noise timestamp.
    let segments: [(usize, u32, u8, Option<u32>); 16] = [
        (200, 162, 80, None),
        (238, 1156, 230, Some(5781671)),
        (275, 1193, 210, Some(5966643)),
        (312, 1229, 190, Some(6146652)),
        (389, 1265, 170, Some(6326628)),
        (487, 1343, 230, Some(6716643)),
        (586, 1442, 120, Some(7211678)),
        (685, 1542, 120, Some(7711625)),
        (784, 1642, 120, Some(8211609)),
        (883, 1742, 120, Some(8711615)),
        (982, 1842, 120, Some(9211590)),
        (1081, 1942, 120, Some(9711680)),
        (1180, 2042, 120, Some(10211609)),
        (1279, 2142, 120, Some(10711608)),
        (1378, 2242, 120, Some(11211626)),
        (1426, 2342, 120, Some(11711617)),
    ];
    let timings = include_bytes!("../assets/loader-irq.bin");
    let mut start = 0;
    for (note, (end, irq, pitch, noise)) in segments.into_iter().enumerate() {
        let delays = &timings[start..end];
        start = end;
        for (step, &delay) in delays.iter().enumerate() {
            let n = step.saturating_sub(1) as u32;
            let (tick, key) = if note == 0 {
                (irq + n * 5, pitch.wrapping_add(step as u8))
            } else {
                (
                    irq + n + 2 * (n / 64),
                    pitch - if step == 0 { 0 } else { 1 + (n % 64) as u8 },
                )
            };
            // Measured MOS service latency within each IRQ, in 500 kHz clocks.
            let at = tick * crate::audio::SERVICE as u32
                + if step == 1 { 1400 } else { 1170 }
                + u32::from(delay);
            let divider = crate::chip::pitch_divider(key) - 2;
            writes.push((at, Chip::latch_pitch(2, divider)));
            writes.push((at + Chip::CONTINUATION_DELAY, Chip::continue_pitch(divider)));
            match (note, step) {
                (0, 1) => writes.extend([(811554, 0xf3), (811660, 0xe7)]),
                (1, 0) => writes.push((5781416, 0xde)),
                (_, 1) => {
                    if let Some(clock) = noise {
                        writes.push((clock, Chip::set_level(3, note.saturating_sub(6) as u8)));
                    }
                }
                _ => {}
            }
        }
    }
    debug_assert!(writes.windows(2).all(|w| w[0].0 < w[1].0));
    writes
}

pub struct LoaderAudio {
    chip: Chip,
    writes: std::iter::Peekable<std::vec::IntoIter<(u32, u8)>>,
    clock: u32,
    phase: u32,
    produced: usize,
    last: i8,
}
impl LoaderAudio {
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
    pub fn sample_at(&mut self, index: usize) -> i8 {
        while self.produced <= index {
            self.last = self.next();
            self.produced += 1;
        }
        self.last
    }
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
            .clamp(-127., 127.) as i8
    }
}
