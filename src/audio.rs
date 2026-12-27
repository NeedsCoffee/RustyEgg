#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustyegg::game::Note;
use std::collections::VecDeque;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use std::sync::mpsc::{self, Sender};

#[derive(Clone, Copy, Default)]
enum Stage {
    #[default]
    Attack,
    Decay,
    Sustain,
    Release,
}

const RECORDS: &[u8; 42] = include_bytes!("../assets/envelopes.bin");
const ENVELOPES: [Envelope; 3] = {
    let records = RECORDS.as_chunks::<14>().0;
    [
        Envelope::decode(&records[0]),
        Envelope::decode(&records[1]),
        Envelope::decode(&records[2]),
    ]
};

#[derive(Clone, Copy, PartialEq)]
enum EnvelopeId {
    Movement,
    Death,
    Pickup,
}

impl EnvelopeId {
    fn from_number(number: u8) -> Self {
        match number {
            1 => Self::Movement,
            2 => Self::Death,
            3 => Self::Pickup,
            _ => panic!("unknown sound envelope"),
        }
    }
}

struct Envelope {
    deltas: [i8; 4],
    peak: i32,
    hold: i32,
}

impl Envelope {
    // BBC ENVELOPE records end with four signed increments and two biased targets.
    const fn decode(record: &[u8; 14]) -> Self {
        Self {
            deltas: [
                record[8].cast_signed(),
                record[9].cast_signed(),
                record[10].cast_signed(),
                record[11].cast_signed(),
            ],
            peak: record[12] as i32 + 1,
            hold: record[13] as i32 + 1,
        }
    }

    fn advance(&self, stage: &mut Stage, volume: &mut i32) {
        let delta = i32::from(self.deltas[*stage as usize]);
        *volume = (*volume + delta).clamp(0, 127);
        let (target, next) = match stage {
            Stage::Attack => (self.peak, Stage::Decay),
            Stage::Decay => (self.hold, Stage::Sustain),
            Stage::Sustain | Stage::Release => return,
        };
        if (delta > 0 && *volume >= target) || (delta < 0 && *volume <= target) {
            *volume = target;
            *stage = next;
        }
    }
}

#[derive(Default)]
struct Voice {
    queue: VecDeque<Note>,
    divider: u16,
    remaining: u32,
    envelope: Option<EnvelopeId>,
    stage: Stage,
    volume: i32,
}
impl Voice {
    fn enqueue(&mut self, note: Note) {
        if note.flushes_queue() {
            self.queue.clear();
            self.remaining = 0;
            self.volume = 0;
        }
        self.queue.push_back(note);
    }
    fn service_latency(&self, noise: bool, attack: bool, recent_pitch: bool) -> u64 {
        match (noise, attack) {
            (true, true) => 250,
            (true, false) => 160,
            (false, true) if self.envelope == Some(EnvelopeId::Death) => 175,
            (false, true) if recent_pitch => 230,
            (false, true) => 205,
            (false, false) => 46,
        }
    }

    fn service(&mut self, noise: bool) {
        if self.remaining == 0 {
            if let Some(note) = self.queue.pop_front() {
                self.remaining = u32::from(note.services());

                self.stage = Stage::Attack;
                self.envelope = Some(EnvelopeId::from_number(note.envelope));
                self.volume = 1;

                self.divider = if noise {
                    u16::from(note.pitch & 7)
                } else {
                    crate::chip::pitch_divider(note.pitch)
                };
            } else if self.volume == 0 {
                return;
            }
        }
        if self.remaining == 0 {
            self.stage = Stage::Release;
        }
        ENVELOPES[self.envelope.expect("active voice") as usize]
            .advance(&mut self.stage, &mut self.volume);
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
    const INITIAL_PHASE: u64 = 1_600;
    fn new() -> Self {
        Self {
            chip: Chip::gameplay_start(),
            voices: Default::default(),
            clock: Self::INITIAL_PHASE,
            pending: VecDeque::new(),
            #[cfg(test)]
            emitted: vec![],
            last_pitch_change: None,
        }
    }
    fn enqueue(&mut self, note: Note) {
        self.voices[note.voice()].enqueue(note);
    }
    fn service(&mut self) {
        // Sample offsets from the 100 Hz IRQ. Starting notes incurs
        // extra MOS buffer and pitch lookup work before the first write.
        let mut offset = 0;
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let attack = voice.remaining == 0 && !voice.queue.is_empty();
            voice.service(i == 3);
            if voice.envelope.is_none() {
                continue;
            }
            let recent_pitch = self
                .last_pitch_change
                .is_some_and(|t| self.clock - t < 50_000);
            offset += voice.service_latency(i == 3, attack, recent_pitch);
            let divider = voice.divider;
            if self.chip.period(i) != divider {
                if i == 0 {
                    self.last_pitch_change = Some(self.clock);
                }
                self.pending
                    .push_back((self.clock + offset, Chip::latch_pitch(i, divider)));
                if i == 3 {
                    offset += 72;
                } else {
                    self.pending.push_back((
                        self.clock + offset + u64::from(Chip::CONTINUATION_DELAY),
                        Chip::continue_pitch(divider),
                    ));
                    offset += 84;
                }
            }
            let level = 15 - u8::try_from(voice.volume / 8).unwrap();
            if self.chip.attenuation(i) != level {
                self.pending
                    .push_back((self.clock + offset, Chip::set_level(i, level)));
                offset += 30;
            }
        }
    }
    fn apply_events(&mut self) {
        if self.clock.is_multiple_of(SERVICE) {
            self.service();
        }
        while let Some(write) = self.pending.pop_front_if(|e| e.0 <= self.clock) {
            #[cfg(test)]
            self.emitted.push(write);
            self.chip.write(write.1);
        }
    }
}
#[derive(Clone, Copy)]
pub enum Command {
    SkipIntro,
    Begin,
    Sound(u64, Note),
}

// The service routine samples its queues once per centisecond. Input times
// use the game clock. Device callback boundaries do not choose the IRQ.
pub const SERVICE: u64 = crate::chip::CLOCK_HZ as u64 * Note::SERVICE_MS as u64 / 1000;
const LOADER_SAMPLES: u64 = crate::intro::LAST_FIELD as u64 * crate::loader_audio::SAMPLE_HZ as u64
    / crate::intro::FIELD_HZ as u64;
fn service_time(ms: u64) -> u64 {
    (ms / u64::from(Note::SERVICE_MS) + 1) * SERVICE
}

struct Output {
    synth: Synth,
    queue: VecDeque<(u64, Note)>,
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
    fn schedule(&mut self, time: u64, note: Note) {
        let due = service_time(time);
        self.next_event = self.next_event.min(due);
        self.queue.push_back((due, note));
    }
    fn process_events(&mut self) {
        let clock = self.synth.clock;
        while let Some((_, note)) = self.queue.pop_front_if(|v| v.0 <= clock) {
            self.synth.enqueue(note);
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
        let count = (crate::chip::CLOCK_HZ - self.phase).div_ceil(self.rate);
        self.phase = self.phase + count * self.rate - crate::chip::CLOCK_HZ;
        let end = self.synth.clock + u64::from(count);
        while self.synth.clock < end {
            if self.synth.clock >= self.next_event {
                self.process_events();
            }
            let stop = end.min(self.next_event);
            self.synth
                .chip
                .accumulate(u32::try_from(stop - self.synth.clock).unwrap(), &mut sum);
            self.synth.clock = stop;
        }
        sum / num_traits::ToPrimitive::to_f32(&count).unwrap()
    }
}

pub struct Mixer {
    output: Output,
    running: bool,
    preroll: usize,
    loader: crate::loader_audio::LoaderAudio,
    position: Option<u64>,
}

impl Mixer {
    pub fn new(rate: u32) -> Self {
        Self {
            output: Output::new(rate),
            running: false,
            preroll: 0,
            loader: crate::loader_audio::LoaderAudio::new(),
            position: Some(0),
        }
    }
    pub fn command(&mut self, command: Command, frames: usize) {
        match command {
            Command::SkipIntro => self.position = None,
            Command::Begin => {
                self.running = true;
                self.preroll =
                    frames + self.output.rate as usize / (1000 / usize::from(Note::SERVICE_MS));
            }
            Command::Sound(ms, note) => self.output.schedule(ms, note),
        }
    }
    pub fn sample(&mut self) -> f32 {
        if let Some(position) = self.position {
            let index = position / u64::from(self.output.rate);
            if index < LOADER_SAMPLES {
                self.position = Some(position + u64::from(crate::loader_audio::SAMPLE_HZ));
                return f32::from(self.loader.sample_at(usize::try_from(index).unwrap())) / 128.0;
            }
            self.position = None;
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
    use cpal::SampleFormat::{F32, F64, I8, I16, I32, I64, U8, U16, U32, U64};
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("No audio output")?;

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
    if rate > crate::chip::CLOCK_HZ {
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
            if synth.clock.is_multiple_of(SERVICE) {
                synth.service();
                events.extend(synth.pending.iter().map(|(t, b)| (t - 1600, *b)));
                while let Some((_, b)) = synth.pending.pop_front() {
                    synth.chip.write(b);
                }
            }
            synth.clock += 1;
        }
        if fields[0] == "sound" {
            let [channel, _, envelope, _, pitch, _, duration, _] =
                include_bytes!("../tests/fixtures/sounds.bin")
                    .as_chunks::<8>()
                    .0[fields[3].parse::<usize>().unwrap()];
            synth.enqueue(Note {
                channel,
                envelope,
                pitch,
                duration,
            });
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
        for event in game.sounds.drain(..) {
            scheduled.push((time + u64::from(event.offset_ms), event.note));
            output.schedule(time + u64::from(event.offset_ms), event.note);
        }
        time += u64::from(game.step_ms);
        if game.ticks > last_tick {
            let tick = game.ticks - 1;
            max_tick = max_tick.max((time * 500).abs_diff(times[tick]));
            if alternate {
                let start = tick * 21584 + 1104;
                assert!(
                    game.screen()[..] == frames[start..start + 20480],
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
