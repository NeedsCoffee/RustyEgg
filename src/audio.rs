#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use std::sync::mpsc::{self, Sender};
#[derive(Default)]
struct Voice {
    queue: VecDeque<[u8; 8]>,
    divider: u32,
    remaining: u32,
    envelope: usize,
    stage: usize,
    volume: i32,
}
impl Voice {
    fn enqueue(&mut self, note: [u8; 8]) {
        if note[0] & 16 != 0 {
            self.queue.clear();
            self.remaining = 0;
            self.volume = 0;
        }
        self.queue.push_back(note);
    }
    fn service(&mut self, noise: bool) {
        if self.remaining == 0 {
            if let Some(note) = self.queue.pop_front() {
                self.remaining = 5 * note[6] as u32 - u32::from(note[0] & 16 != 0);

                self.stage = 0;
                self.envelope = note[2] as usize;
                self.volume = 1;

                self.divider = if noise {
                    u32::from(note[4] & 7)
                } else {
                    let bytes = include_bytes!("../assets/divisors.bin");
                    let offset = note[4] as usize * 2;
                    u16::from_le_bytes([bytes[offset], bytes[offset + 1]]) as u32
                };
            } else if self.volume == 0 {
                return;
            }
        }
        {
            let env = &include_bytes!("../assets/envelopes.bin")[(self.envelope - 1) * 14..];
            if self.remaining == 0 {
                self.stage = 3;
            }
            let delta = env[8 + self.stage] as i8 as i32;
            self.volume = (self.volume + delta).clamp(0, 127);
            if self.stage < 2 {
                // MOS &080B stores amplitude biased by -64. AL=126 peaks at +63.
                let target = i32::from(env[12 + self.stage]) + 1;
                if (delta > 0 && self.volume >= target) || (delta < 0 && self.volume <= target) {
                    self.volume = target;
                    self.stage += 1;
                }
            }
        }
        self.remaining = self.remaining.saturating_sub(1);
    }
}

use crate::chip::Chip;
struct Synth {
    chip: Chip,
    voices: [Voice; 4],
    clock: u64,
    pending: VecDeque<(u64, u8)>,
    #[cfg(test)]
    emitted: Vec<(u64, u8)>,
    last_pitch_change: Option<u64>,
}
impl Synth {
    fn new() -> Self {
        Self {
            chip: Chip::gameplay_start(),
            voices: Default::default(),
            clock: 1600,
            pending: VecDeque::new(),
            #[cfg(test)]
            emitted: vec![],
            last_pitch_change: None,
        }
    }
    fn enqueue(&mut self, note: [u8; 8]) {
        self.voices[3 - (note[0] & 3) as usize].enqueue(note);
    }
    fn service(&mut self) {
        // Sample offsets from the 100 Hz IRQ. Starting notes incurs
        // extra MOS buffer and pitch lookup work before the first write.
        let mut offset = 0;
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let attack = voice.remaining == 0 && !voice.queue.is_empty();
            voice.service(i == 3);
            if voice.envelope == 0 {
                continue;
            }
            offset += match (i, attack) {
                (3, true) => 250,
                (3, false) => 160,
                (_, true) if voice.envelope == 2 => 175,
                (_, true)
                    if self
                        .last_pitch_change
                        .is_some_and(|t| self.clock - t < 50000) =>
                {
                    230
                }
                (_, true) => 205,
                (_, false) => 46,
            };
            let divider = voice.divider as u16;
            if self.chip.periods[i] != divider {
                if i == 0 {
                    self.last_pitch_change = Some(self.clock);
                }
                self.pending.push_back((
                    self.clock + offset,
                    0x80 | (i as u8 * 32) | (divider as u8 & 15),
                ));
                if i != 3 {
                    self.pending
                        .push_back((self.clock + offset + 25, (divider >> 4) as u8));
                    offset += 84;
                } else {
                    offset += 72;
                }
            }
            let level = 15 - (voice.volume / 8) as u8;
            if self.chip.attenuation[i] != level {
                self.pending
                    .push_back((self.clock + offset, 0x90 | (i as u8 * 32) | level));
                offset += 30;
            }
        }
    }
    fn apply_events(&mut self) {
        if self.clock.is_multiple_of(5000) {
            self.service();
        }
        while self.pending.front().is_some_and(|e| e.0 <= self.clock) {
            let write = self.pending.pop_front().unwrap();
            #[cfg(test)]
            self.emitted.push(write);
            self.chip.write(write.1);
        }
    }
}
pub enum Command {
    SkipIntro,
    Begin,
    Sound(u64, [u8; 8]),
}

// The service routine samples its queues once per centisecond. Input times
// use the game clock. Device callback boundaries do not choose the IRQ.
const SERVICE: u64 = 5000;
fn service_time(ms: u64) -> u64 {
    (ms / 10 + 1) * SERVICE
}

struct Output {
    synth: Synth,
    queue: VecDeque<(u64, [u8; 8])>,
    next_event: u64,
    phase: u32,
    rate: u32,
}
impl Output {
    fn new(rate: u32) -> Self {
        Self {
            synth: Synth::new(),
            queue: VecDeque::new(),
            next_event: 0,
            phase: 0,
            rate,
        }
    }
    fn schedule(&mut self, time: u64, note: [u8; 8]) {
        let due = service_time(time);
        self.next_event = self.next_event.min(due);
        self.queue.push_back((due, note));
    }
    fn process_events(&mut self) {
        let clock = self.synth.clock;
        while self.queue.front().is_some_and(|v| v.0 <= clock) {
            self.synth.enqueue(self.queue.pop_front().unwrap().1);
        }
        self.synth.apply_events();
        // Note deadlines always fall on service boundaries. Only pending
        // chip writes can interrupt the interval before the next service.
        self.next_event = clock + SERVICE - clock % SERVICE;
        if let Some(&(write, _)) = self.synth.pending.front() {
            self.next_event = self.next_event.min(write);
        }
    }
    fn sample(&mut self) -> f32 {
        let mut sum = 0.;
        let count = (500000 - self.phase).div_ceil(self.rate);
        self.phase = self.phase + count * self.rate - 500000;
        let end = self.synth.clock + u64::from(count);
        while self.synth.clock < end {
            if self.synth.clock >= self.next_event {
                self.process_events();
            }
            let stop = end.min(self.next_event);
            self.synth
                .chip
                .accumulate((stop - self.synth.clock) as u32, &mut sum);
            self.synth.clock = stop;
        }
        sum / count as f32
    }
}

pub struct Mixer {
    output: Output,
    running: bool,
    preroll: usize,
    loader: crate::loader_audio::LoaderAudio,
    position: u64,
}

impl Mixer {
    pub fn new(rate: u32) -> Self {
        Self {
            output: Output::new(rate),
            running: false,
            preroll: 0,
            loader: crate::loader_audio::LoaderAudio::new(),
            position: 0,
        }
    }
    pub fn command(&mut self, command: Command, frames: usize) {
        match command {
            Command::SkipIntro => self.position = u64::MAX,
            Command::Begin => {
                self.running = true;
                self.preroll = frames + self.output.rate as usize / 100;
            }
            Command::Sound(ms, note) => self.output.schedule(ms, note),
        }
    }
    pub fn sample(&mut self) -> f32 {
        let index = (self.position / self.output.rate as u64) as usize;
        if self.position != u64::MAX && index < 1192 * 480 {
            self.position += 24000;
            return self.loader.sample_at(index) as f32 / 128.0;
        }
        if !self.running || self.preroll != 0 {
            self.preroll = self.preroll.saturating_sub(1);
            return 0.0;
        }
        self.output.sample()
    }
}

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
type Playback = (cpal::Stream, Sender<Command>);
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
#[inline(never)]
pub fn start() -> Result<Playback, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No audio output")?;
    use cpal::SampleFormat::*;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let config = supported.config();
    // Share stream setup and command handling across all device formats.
    // Only the conversion at the end of each buffer depends on the sample type.
    let format = supported.sample_format();
    let render: fn(&mut cpal::Data, usize, &mut Mixer) = match format {
        F32 => render_samples::<f32>,
        F64 => render_samples::<f64>,
        I8 => render_samples::<i8>,
        I16 => render_samples::<i16>,
        I32 => render_samples::<i32>,
        I64 => render_samples::<i64>,
        U8 => render_samples::<u8>,
        U16 => render_samples::<u16>,
        U32 => render_samples::<u32>,
        U64 => render_samples::<u64>,
        other => return Err(format!("Unsupported output format {other}")),
    };
    let rate = config.sample_rate.0;
    let channels = config.channels as usize;
    let (tx, rx) = mpsc::channel::<Command>();
    if rate > 500000 {
        return Err("Output rate exceeds the internal clock".into());
    }
    let mut mixer = Mixer::new(rate);
    let stream = device
        .build_output_stream_raw(
            &config,
            format,
            move |data, _| {
                for command in rx.try_iter() {
                    mixer.command(command, data.len() / channels);
                }
                render(data, channels, &mut mixer);
            },
            |e| eprintln!("Audio output failed {e}"),
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, tx))
}

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
fn render_samples<T: cpal::SizedSample + cpal::FromSample<f32>>(
    data: &mut cpal::Data,
    channels: usize,
    mixer: &mut Mixer,
) {
    let samples = data.as_slice_mut::<T>().expect("output format changed");
    for frame in samples.chunks_mut(channels) {
        frame.fill(T::from_sample(mixer.sample()));
    }
}

#[test]
fn chip_waveform() {
    assert_eq!(
        include_bytes!("../tests/fixtures/alternate-chip-state.bin"),
        include_bytes!("../assets/chip-state.bin")
    );
    for prefix in ["tests/fixtures/", "tests/fixtures/alternate-"] {
        let pcm = std::fs::read(format!("{prefix}reference.f32")).unwrap();
        let trace = std::fs::read_to_string(format!("{prefix}audio.csv")).unwrap();
        let mut chip = Chip::gameplay_start();
        let mut pos = 0;
        for row in trace.lines() {
            let fields: Vec<_> = row.split(',').collect();
            let end = fields[2].parse::<usize>().unwrap();
            while pos < end {
                let expected = f32::from_le_bytes(pcm[pos * 4..pos * 4 + 4].try_into().unwrap());
                assert_eq!(chip.sample(), expected, "{prefix} sample {pos}");
                pos += 1;
            }
            if fields[0] == "write" {
                chip.write(fields[3].parse().unwrap());
            }
        }
        assert_eq!(pos * 4, pcm.len());
    }
}

#[test]
fn mos_timing() {
    let mut synth = Synth::new();

    let mut events = Vec::new();
    let mut expected = Vec::new();
    for row in include_str!("../tests/fixtures/audio.csv").lines() {
        let fields: Vec<_> = row.split(',').collect();
        let end = fields[2].parse::<u64>().unwrap();
        while synth.clock < end + 1600 {
            if synth.clock.is_multiple_of(5000) {
                synth.service();
                events.extend(synth.pending.iter().map(|(t, b)| (t - 1600, *b)));
                while let Some((_, b)) = synth.pending.pop_front() {
                    synth.chip.write(b);
                }
            }
            synth.clock += 1;
        }
        if fields[0] == "sound" {
            synth.enqueue(
                include_bytes!("../tests/fixtures/sounds.bin")
                    .as_chunks::<8>()
                    .0[fields[3].parse::<usize>().unwrap()],
            );
        }
        if fields[0] == "write" {
            expected.push((end, fields[3].parse::<u8>().unwrap()));
        }
    }
    let mut worst = 0;
    for (i, (a, b)) in events.iter().zip(&expected).enumerate() {
        assert_eq!(a.1, b.1, "event {i} {a:?} {b:?}");
        worst = worst.max(a.0.abs_diff(b.0));
    }
    assert_eq!(events.len(), expected.len());
    println!("maximum timing error {worst} samples");
    assert!(worst <= 150);
}

#[test]
fn native_sound_timing() {
    check_native(false);
}
#[test]
fn independent_replay() {
    check_native(true);
}
#[cfg(test)]
fn check_native(alternate: bool) {
    let prefix = if alternate {
        "tests/fixtures/alternate-"
    } else {
        "tests/fixtures/"
    };
    let trace = std::fs::read_to_string(format!("{prefix}audio.csv")).unwrap();
    let frames = std::fs::read(format!("{prefix}game.bin")).unwrap();
    let times: Vec<_> = trace
        .lines()
        .filter(|l| l.starts_with("tick,"))
        .map(|l| l.split(',').nth(2).unwrap().parse::<u64>().unwrap())
        .collect();
    assert_eq!(times.len(), if alternate { 240 } else { 356 });
    let mut max_tick = 0;

    let mut game = rustyegg::game::Game::boot();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    let mut output = Output::new(500000);
    let mut scheduled = vec![];
    let mut time = 0u64;
    for _ in 0..1000 {
        let key = if alternate {
            [2, 18, 1, 9, 17, 1, 4, 2][(game.ticks - 1) / 30]
        } else {
            match game.ticks {
                0..35 => 1,
                35..55 => 17,
                55..90 => 2,
                90..150 => 10,
                150..240 => 1,
                _ => 10,
            }
        };
        game.keys.clear();
        for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if key & (1 << j) != 0 {
                game.keys.push(k);
            }
        }
        let last_tick = game.ticks;
        game.step();
        for (note, offset) in game.sounds.drain(..).zip(&game.sound_offsets) {
            scheduled.push((time + u64::from(*offset), note));
            output.schedule(time + u64::from(*offset), note);
        }
        time += u64::from(game.step_ms);
        if game.ticks > last_tick {
            let tick = game.ticks - 1;
            max_tick = max_tick.max((time * 500).abs_diff(times[tick]));
            if alternate {
                let start = tick * 21584 + 1104;
                assert!(
                    game.m[0x3000..0x8000] == frames[start..start + 20480],
                    "screen at {tick}"
                );
            }
        }
        if game.ticks == times.len() {
            break;
        }
    }
    let pcm = std::fs::read(format!("{prefix}reference.f32")).unwrap();
    let mut squared = 0.;
    let mut power = 0.;
    let mut output_power = 0.;
    for b in pcm.as_chunks::<4>().0 {
        let expected = f64::from(f32::from_le_bytes(*b));
        let actual = f64::from(output.sample());
        squared += (actual - expected).powi(2);
        power += expected * expected;
        output_power += actual * actual;
    }
    let events: Vec<_> = output
        .synth
        .emitted
        .into_iter()
        .map(|(t, b)| (t - 1600, b))
        .collect();
    let mut worst = 0;
    for (i, line) in trace
        .lines()
        .filter(|s| s.starts_with("write,"))
        .enumerate()
    {
        let fields: Vec<_> = line.split(',').collect();
        let sample = fields[2].parse::<u64>().unwrap();
        let value = fields[3].parse::<u8>().unwrap();
        assert_eq!(
            events[i].1, value,
            "event {i} expected at {sample} got {:?}",
            events[i]
        );
        let diff = events[i].0.abs_diff(sample);
        if diff > 150 {
            println!("event {i} diff {diff}");
        }
        worst = worst.max(diff);
    }
    println!("max_tick {max_tick}");
    assert_eq!(
        events.len(),
        trace.lines().filter(|l| l.starts_with("write,")).count()
    );
    assert!(max_tick < 1500);
    let gain_db = 10. * (output_power / power).log10();
    println!("RMS level difference {gain_db} dB");
    assert!(gain_db.abs() < 0.01);
    assert!(squared / power < 0.30);
    for rate in [44100u32, 48000, 96000] {
        let mut device = Output::new(rate);
        for &(ms, note) in &scheduled {
            device.schedule(ms, note);
        }
        let mut ref_energy = 0.;
        let mut actual_energy = 0.;
        let mut difference = 0.;
        let frames = (pcm.len() / 4) as u64 * u64::from(rate) / 500000;
        let mut previous = 0;
        for frame in 1..=frames {
            let end = (frame * 500000).div_ceil(u64::from(rate)) as usize;
            let sum: f64 = pcm[previous * 4..end * 4]
                .as_chunks::<4>()
                .0
                .iter()
                .map(|b| f64::from(f32::from_le_bytes(*b)))
                .sum();
            let reference = sum / (end - previous) as f64;
            let value = f64::from(device.sample());
            previous = end;
            ref_energy += reference * reference;
            actual_energy += value * value;
            difference += (value - reference).powi(2);
        }
        let level = 10. * (actual_energy / ref_energy).log10();
        let error = (difference / frames as f64).sqrt();
        println!("{prefix} {rate} Hz, RMS error {error:.6}, gain {level:.5} dB");
        assert!(level.abs() < 0.01 && error < 0.025);
    }
    println!(
        "native worst {worst} RMS {} signal {} normalized {}",
        (squared / (pcm.len() / 4) as f64).sqrt(),
        (power / (pcm.len() / 4) as f64).sqrt(),
        (squared / power).sqrt()
    );
    assert!(worst <= 150);
}

#[test]
fn generated_intro_preserves_every_playable_sample() {
    let source = include_bytes!("../assets/intro.pcm");
    let mut mixer = Mixer::new(24000);
    for (i, &byte) in source[..1192 * 480].iter().enumerate() {
        assert_eq!(mixer.sample(), byte as i8 as f32 / 128., "intro sample {i}");
    }
    assert_eq!(mixer.sample(), 0.);
}
