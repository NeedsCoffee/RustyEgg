//! Mix loader and gameplay on separate timelines. Device callbacks consume mono samples at their negotiated rate.

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rustyegg::game::Note;
use std::collections::VecDeque;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use std::sync::mpsc::{self, Sender};

/// Amplitude envelope segment selected on a service interrupt.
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

/// One-based game identifiers mapped to the three stored records.
#[derive(Clone, Copy, PartialEq)]
enum EnvelopeId {
    Movement,
    Death,
    Pickup,
}

impl EnvelopeId {
    /// Reject envelope numbers outside the game data.
    fn from_number(number: u8) -> Self {
        match number {
            1 => Self::Movement,
            2 => Self::Death,
            3 => Self::Pickup,
            _ => panic!("unknown sound envelope"),
        }
    }
}

/// Signed amplitude slopes and targets from a BBC envelope.
struct Envelope {
    deltas: [i8; 4],
    peak: i32,
    hold: i32,
}

impl Envelope {
    // BBC ENVELOPE records end with four signed increments and two biased targets.
    /// Read the amplitude tail of a fourteen-byte record.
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

    /// Apply one slope and transition at the appropriate target.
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

/// One channel with pending notes and current envelope progress.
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
    /// Replace pending notes when the channel flush bit is set.
    fn enqueue(&mut self, note: Note) {
        if note.flushes_queue() {
            self.queue.clear();
            self.remaining = 0;
            self.volume = 0;
        }
        self.queue.push_back(note);
    }

    /// Return the delay this voice adds to the interrupt’s running write offset.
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

    /// Start queued notes and advance amplitude and duration once per interrupt.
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
/// Chip clock, voices and delayed register writes.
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
    /// Start with captured gameplay divider phases.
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

    /// Route a note to its mapped chip voice.
    fn enqueue(&mut self, note: Note) {
        self.voices[note.voice()].enqueue(note);
    }

    /// Schedule register changes in interrupt order with per-voice latency.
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

    /// Service queues before applying writes due on this chip tick.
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

/// Messages sent by the session in simulation order.
#[derive(Clone, Copy)]
pub enum Command {
    /// Stop consuming loader samples immediately.
    SkipIntro,
    /// Arm gameplay after a buffer plus one service interval.
    Begin,
    /// Absolute simulation time in milliseconds and its note.
    Sound(u64, Note),
}

// The service routine samples its queues once per centisecond. Input times
// use the game clock. Device callback boundaries do not choose the IRQ.
pub const SERVICE: u64 = crate::chip::CLOCK_HZ as u64 * Note::SERVICE_MS as u64 / 1000;
const LOADER_SAMPLES: u64 = crate::intro::LAST_FIELD as u64 * crate::intro::audio::SAMPLE_HZ as u64
    / crate::intro::FIELD_HZ as u64;
/// Map milliseconds to the strictly following service boundary in chip ticks.
fn service_time(ms: u64) -> u64 {
    (ms / u64::from(Note::SERVICE_MS) + 1) * SERVICE
}

/// Device-rate converter with a fractional phase and ordered note deadlines.
struct Output {
    synth: Synth,
    queue: VecDeque<(u64, Note)>,
    next_event: u64,
    phase: u32,
    rate: u32,
}
impl Output {
    /// Initialise for a positive device rate no higher than the chip clock.
    fn new(rate: u32) -> Self {
        Self {
            synth: Synth::new(),
            queue: VecDeque::new(),
            next_event: 0,
            phase: 0,
            rate,
        }
    }

    /// Queue a simulation timestamp in milliseconds for the next service.
    fn schedule(&mut self, time: u64, note: Note) {
        let due = service_time(time);
        self.next_event = self.next_event.min(due);
        self.queue.push_back((due, note));
    }

    /// Admit due notes and locate the next interrupt or earlier register write.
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

    /// Average one device interval, splitting at every pending chip event.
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

/// Sequential mono source shared by all output backends.
pub struct Mixer {
    output: Output,
    running: bool,
    preroll: usize,
    loader: crate::intro::audio::LoaderAudio,
    position: Option<u64>,
}

impl Mixer {
    /// Prepare loader and gameplay for a positive rate up to 500 kHz.
    pub fn new(rate: u32) -> Self {
        Self {
            output: Output::new(rate),
            running: false,
            preroll: 0,
            loader: crate::intro::audio::LoaderAudio::new(),
            position: Some(0),
        }
    }

    /// Apply a command using the current buffer length in frames for startup preroll.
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

    /// Return the next loader, silence or gameplay sample and advance that timeline.
    pub fn sample(&mut self) -> f32 {
        if let Some(position) = self.position {
            let index = position / u64::from(self.output.rate);
            if index < LOADER_SAMPLES {
                self.position = Some(position + u64::from(crate::intro::audio::SAMPLE_HZ));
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
/// Start the default CPAL stream and return its command sender or a device error.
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

/// Convert mono output to the callback sample type and replicate across channels.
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

#[cfg(test)]
#[path = "../tests/session/audio.rs"]
mod tests;
