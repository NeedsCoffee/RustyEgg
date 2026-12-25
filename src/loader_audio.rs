// CHUCKIE lines 50-70, 580-590, 640 and 680-700. The first envelope
// falls for 64 steps and repeats. The second rises every fifth IRQ.
use crate::chip::Chip;

fn commands() -> Vec<(u32, u8)> {
    let mut writes = Vec::with_capacity(2871);
    writes.push((146143, 0x9f)); // End the MOS boot beep.
    // Pitch steps consumed before each SOUND command replaces the envelope.
    let starts = [
        0, 200, 238, 275, 312, 389, 487, 586, 685, 784, 883, 982, 1081, 1180, 1279, 1378, 1426,
    ];
    let noise = [
        5781671, 5966643, 6146652, 6326628, 6716643, 7211678, 7711625, 8211609, 8711615, 9211590,
        9711680, 10211609, 10711608, 11211626, 11711617,
    ];
    let timings = include_bytes!("../assets/loader-irq.bin");
    for (note, range) in starts.windows(2).enumerate() {
        let (irq, pitch) = match note {
            0 => (162, 80u8),
            1..=4 => ([1156, 1193, 1229, 1265][note - 1], 250 - 20 * note as u8),
            5 => (1343, 230),
            _ => (1442 + (note as u32 - 6) * 100, 120),
        };
        for (step, &delay) in timings[range[0]..range[1]].iter().enumerate() {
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
            let at = tick * 5000 + if step == 1 { 1400 } else { 1170 } + u32::from(delay);
            let i = key as usize * 2;
            let table = include_bytes!("../assets/divisors.bin");
            let divider = u16::from_le_bytes([table[i], table[i + 1]]) - 2;
            writes.push((at, 0xc0 | (divider as u8 & 15)));
            writes.push((at + 25, (divider >> 4) as u8));
            match (note, step) {
                (0, 1) => writes.extend([(811554, 0xf3), (811660, 0xe7)]),
                (1, 0) => writes.push((5781416, 0xde)),
                (_, 1) => writes.push((noise[note - 1], 0xf0 + note.saturating_sub(6) as u8)),
                _ => {}
            }
        }
    }
    debug_assert!(writes.windows(2).all(|w| w[0].0 < w[1].0));
    writes
}

pub struct LoaderAudio {
    chip: Chip,
    writes: std::vec::IntoIter<(u32, u8)>,
    clock: u32,
    phase: u32,
    produced: usize,
    last: i8,
}
impl LoaderAudio {
    pub fn new() -> Self {
        Self {
            chip: Chip::loader_start(),
            writes: commands().into_iter(),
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
        while self.phase < 500000 {
            while self
                .writes
                .as_slice()
                .first()
                .is_some_and(|w| w.0 == self.clock)
            {
                self.chip.write(self.writes.next().unwrap().1);
            }
            sum += f64::from(self.chip.sample());
            count += 1;
            self.clock += 1;
            self.phase += 24000;
        }
        self.phase -= 500000;
        (127. * sum / f64::from(count) + 0.5)
            .floor()
            .clamp(-127., 127.) as i8
    }
}
