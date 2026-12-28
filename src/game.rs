pub use input::Control;
pub use ranking::{Ranking, Score};
const KEY_CHARACTERS: &[u8; 128] = include_bytes!("../assets/keys.bin");
pub const NAME_BYTES: usize = 8;

pub type HighScores = [Ranking; 10];

const FRAME_CYCLES: u64 = 60_000;
const MAX_STEP_CYCLES: u64 = 3_000_000;

#[derive(Clone, Copy)]
struct FrameContext {
    start: u64,
    playing: bool,
    bonus: bool,
}

const CYCLES_PER_MS: u64 = 2_000;

// The host clock wraps at 16 bits after each duration calculation.
const fn wrapping_millis(value: u64) -> u16 {
    let [low, high, ..] = value.to_le_bytes();
    u16::from_le_bytes([low, high])
}

#[derive(Clone, Default, PartialEq)]
struct KeyboardResponse {
    pressed: bool,
    selected: Option<u8>,
}

#[derive(Clone, Default, PartialEq)]
struct SoundPacing {
    movement_audio: bool,
    bonus_audio: bool,
    // MOS blocks the seventh tone until the first completes.
    tone_queue: [Option<u16>; 6],
}

#[derive(Clone, Default, PartialEq)]
struct Shortcuts {
    level_skip_held: bool,
    add_life_held: bool,
    used_shortcut: [bool; GameState::PLAYER_SLOTS as usize],
}

#[derive(Clone, Default, PartialEq)]
struct PendingSaves {
    keys: bool,
    scores: bool,
}

#[derive(Clone)]
#[cfg_attr(test, derive(PartialEq))]
pub struct Game {
    desktop_keyboard: bool,
    shortcuts: Shortcuts,
    pacing: SoundPacing,
    cycles: u64,
    presentation: u64,
    pub step_ms: u16,
    first_update: bool,
    irq_delay_ms: u16,
    bonus_remainder: u64,
    state: Box<GameState>,
    #[cfg(test)]
    a: u8,
    #[cfg(test)]
    x: u8,
    #[cfg(test)]
    y: u8,
    pending: phase::Pending,
    #[cfg(test)]
    continuations: Vec<Phase>,
    #[cfg(test)]
    sp: u8,
    #[cfg(test)]
    c: bool,
    #[cfg(test)]
    z: bool,
    #[cfg(test)]
    n: bool,
    phase: Phase,
    #[cfg(test)]
    request: Request,
    keyboard: KeyboardResponse,
    name_row: Option<usize>,
    #[cfg(not(test))]
    accepted_name: [u8; NAME_BYTES],
    death_notes: &'static [[u8; 2]],
    player_polls: u16,
    attract_wait: u8,
    #[cfg(test)]
    candidate: u8,
    #[cfg(test)]
    conflicts: [u8; 2],
    #[cfg(test)]
    binding_index: u8,
    menu_ticks: u16,
    pub keys: Vec<u8>,
    pub sounds: Vec<SoundEvent>,
    vdu: mode2::Decoder,
    pub name: Option<String>,
    initial_scores: Option<HighScores>,
    pending_saves: PendingSaves,
    initial_keys: Option<[u8; 5]>,
    #[cfg(test)]
    trace_site: u16,
    #[cfg(test)]
    comparing_reference: bool,
    #[cfg(test)]
    transitions: bool,
    #[cfg(test)]
    late: Option<(usize, usize)>,
    prompt_wait: u8,
    pub ticks: usize,
}
mod actors;
mod assets;
mod board;
#[cfg(test)]
#[path = "../tests/game/comparison.rs"]
mod comparison;
mod input;
mod mode2;
pub use mode2::{
    BAND_BYTES, BAND_HEIGHT, HEIGHT as LOGICAL_HEIGHT, SCREEN_BYTES, WIDTH as LOGICAL_WIDTH,
};
mod native;
mod phase;
mod player;
mod ranking;
mod rng;
mod state;
use input::FixedKey;
#[cfg(not(test))]
use phase::Phase::{
    self, AskUp, Boot, ChoosePlayers, CommitScore, Configured, ContinueBonus, Delay, EnterScore,
    FirstEnvelope, Initialise, Input, KeyboardRequest, MenuDelay, NextLevel, ReadClock,
    ShowRanking, Spawn, StartBonus, SystemRequest,
};
#[cfg(test)]
use phase::Phase::{self, *};
use state::GameState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SoundEvent {
    pub offset_ms: u16,
    pub note: Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub channel: u8,
    pub envelope: u8,
    pub pitch: u8,
    pub duration: u8,
}
impl Note {
    pub const SERVICE_MS: u16 = 10;
    // BBC SOUND combines the channel number and queue policy in one byte.
    const CHANNEL_MASK: u8 = 0b11;
    const FLUSH_QUEUE: u8 = 1 << 4;
    const QUEUED_TONE: u8 = 3;
    const IMMEDIATE_TONE: u8 = Self::QUEUED_TONE | Self::FLUSH_QUEUE;
    const IMMEDIATE_NOISE: u8 = Self::FLUSH_QUEUE;

    const fn queued_tone(envelope: u8, pitch: u8, duration: u8) -> Self {
        Self {
            channel: Self::QUEUED_TONE,
            envelope,
            pitch,
            duration,
        }
    }
    const fn immediate_tone(envelope: u8, pitch: u8, duration: u8) -> Self {
        Self {
            channel: Self::IMMEDIATE_TONE,
            envelope,
            pitch,
            duration,
        }
    }
    const fn immediate_noise(envelope: u8, pitch: u8, duration: u8) -> Self {
        Self {
            channel: Self::IMMEDIATE_NOISE,
            envelope,
            pitch,
            duration,
        }
    }

    #[must_use]
    pub fn services(self) -> u16 {
        5 * u16::from(self.duration) - u16::from(self.flushes_queue())
    }

    #[must_use]
    pub fn voice(self) -> usize {
        3 - usize::from(self.channel & Self::CHANNEL_MASK)
    }
    #[must_use]
    pub const fn flushes_queue(self) -> bool {
        self.channel & Self::FLUSH_QUEUE != 0
    }

    #[must_use]
    pub const fn command(self) -> [u8; 8] {
        [
            self.channel,
            0,
            self.envelope,
            0,
            self.pitch,
            0,
            self.duration,
            0,
        ]
    }
    #[cfg(test)]
    fn from_command(bytes: &[u8]) -> Self {
        let note = Self {
            channel: bytes[0],
            envelope: bytes[2],
            pitch: bytes[4],
            duration: bytes[6],
        };
        assert_eq!(bytes, note.command());
        note
    }
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
enum Request {
    #[default]
    None,
    DelayFor(u8),
    Key(u8),
    Modifier(u8),
    FirstKey,
    KeyboardBarrier,
    #[cfg(test)]
    Clock,
    #[cfg(test)]
    SystemBarrier,
    Sound(Note),
    Name,
}

#[cfg(test)]
rustyegg_oracle::interpreter!();

// Expand the address increments and block lengths once at startup
// so that each branch and MOS return needs a single indexed lookup.
#[cfg(test)]
fn program_offset(block: u16) -> usize {
    static OFFSETS: std::sync::LazyLock<Vec<u16>> = std::sync::LazyLock::new(|| {
        let mut offsets = vec![u16::MAX; LAST_BLOCK + 1];
        let (mut address, mut offset) = (0, 0);
        for &(gap, length) in SPANS {
            address += usize::from(gap);
            if length != 0 {
                offsets[address] = offset;
                offset += u16::from(length);
            }
        }
        offsets
    });
    let offset = OFFSETS[usize::from(block)];
    assert_ne!(offset, u16::MAX, "unknown continuation {block:04x}");
    usize::from(offset)
}

#[cfg(test)]
mod original {
    use super::Game;
    include!("../tests/oracle/logic.rs");
    pub(super) fn run(game: &mut Game, block: u16) -> u16 {
        advance(game, block)
    }
}

impl Game {
    #[must_use]
    pub fn desktop() -> Self {
        Self {
            desktop_keyboard: true,
            ..Self::boot()
        }
    }
    pub fn set_player_lives(&mut self, lives: u8) {
        *self.state.active_lives_mut() = lives;
    }

    /// # Panics
    /// Panics if any digit is greater than nine.
    pub fn set_player_score(&mut self, score: Score) {
        self.state.score = Score::from_digits(score.digits).expect("invalid decimal score");
    }

    pub fn kill_player(&mut self) {
        self.state.record_death();
    }

    #[must_use]
    pub fn rankings(&self) -> &HighScores {
        &self.state.rankings
    }

    #[must_use]
    pub fn screen(&self) -> &[u8; mode2::SCREEN_BYTES] {
        &self.state.screen
    }
    #[must_use]
    pub fn key_character(&self, code: u8) -> u8 {
        #[cfg(test)]
        let table = &self.state.keyboard;
        #[cfg(not(test))]
        let table = KEY_CHARACTERS;
        table.get(usize::from(code)).copied().unwrap_or_default()
    }
    #[must_use]
    pub fn checked_binding(&self, index: usize) -> Option<u8> {
        input::Control::POLL
            .get(index)
            .map(|&slot| self.state.bindings.key(slot))
    }

    /// # Panics
    /// Panics for indices outside the five control slots.
    #[must_use]
    pub fn binding(&self, index: usize) -> u8 {
        self.state.bindings.key(input::Control::POLL[index])
    }
    #[must_use]
    pub fn boot() -> Self {
        let mut state = bytemuck::allocation::zeroed_box::<GameState>();
        #[cfg(test)]
        state[..0x3000].copy_from_slice(include_bytes!("../assets/data.bin"));
        #[cfg(not(test))]
        {
            state.bindings = [u8::MAX; 5].into();
        }
        state.motion.drift = 8;
        // A hen-free round retains the initial horizontal positions.
        for (index, x) in [10, 9].into_iter().enumerate() {
            state.set_hen(
                index,
                actors::Hen {
                    x,
                    ..state.hen(index)
                },
            );
        }
        #[cfg(test)]
        {
            state.keyboard = *KEY_CHARACTERS;
        }
        Self {
            desktop_keyboard: false,
            shortcuts: Shortcuts::default(),
            pacing: SoundPacing::default(),
            cycles: 0,
            presentation: 0,
            step_ms: 30,
            first_update: true,
            irq_delay_ms: 0,
            bonus_remainder: 0,
            state,
            #[cfg(test)]
            a: 1,
            #[cfg(test)]
            x: 255,
            #[cfg(test)]
            y: 8,
            pending: phase::Pending::default(),
            #[cfg(test)]
            continuations: Vec::new(),
            #[cfg(test)]
            sp: 255,
            #[cfg(test)]
            c: false,
            #[cfg(test)]
            z: false,
            #[cfg(test)]
            n: false,
            phase: Boot,
            #[cfg(test)]
            request: Request::None,
            keyboard: KeyboardResponse::default(),
            name_row: None,
            #[cfg(not(test))]
            accepted_name: [b'\r'; NAME_BYTES],
            death_notes: &[],
            player_polls: 0,
            attract_wait: 0,
            #[cfg(test)]
            candidate: 0,
            #[cfg(test)]
            conflicts: [0; 2],
            #[cfg(test)]
            binding_index: 0,
            menu_ticks: 0,
            keys: vec![],
            sounds: vec![],
            vdu: mode2::Decoder::default(),
            name: None,
            initial_scores: None,
            pending_saves: PendingSaves::default(),
            initial_keys: None,
            #[cfg(test)]
            transitions: false,
            #[cfg(test)]
            comparing_reference: false,
            #[cfg(test)]
            trace_site: 0,
            #[cfg(test)]
            late: None,
            prompt_wait: 0,
            ticks: 0,
        }
    }
    pub const fn restore_keys_on_boot(&mut self, keys: [u8; 5]) {
        self.initial_keys = Some(keys);
    }
    pub fn take_completed_keys(&mut self) -> Option<[u8; 5]> {
        std::mem::take(&mut self.pending_saves.keys).then(|| self.state.bindings.keys())
    }
    pub const fn restore_scores_on_boot(&mut self, scores: HighScores) {
        self.initial_scores = Some(scores);
    }
    pub fn take_completed_scores(&mut self) -> Option<&HighScores> {
        std::mem::take(&mut self.pending_saves.scores).then_some(&self.state.rankings)
    }
    #[must_use]
    pub fn entering_name(&self) -> bool {
        matches!(self.operation(), Request::Name)
    }
    pub fn echo_name(&mut self, text: &str) {
        let cursor = self.vdu.cursor;
        for byte in text.bytes().chain(std::iter::repeat(b' ')).take(NAME_BYTES) {
            self.write(byte);
        }
        self.vdu.cursor = cursor;
    }
    #[cfg(not(test))]
    const fn transition(&mut self, next: Phase, cycles: u64) -> Phase {
        self.cycles += cycles;
        next
    }

    fn operation(&self) -> Request {
        #[cfg(test)]
        {
            self.request
        }
        #[cfg(not(test))]
        {
            self.pending
                .host
                .map_or(Request::None, |(operation, _)| operation)
        }
    }

    #[cfg(not(test))]
    const fn after_request(&mut self) -> Phase {
        let (_, next) = self
            .pending
            .host
            .take()
            .expect("missing host response phase");
        next
    }

    #[cfg(not(test))]
    const fn exit_attract_mode(&mut self) {
        self.pending.menu = None;
    }

    fn write(&mut self, byte: u8) {
        self.vdu.write(&mut self.state.screen, byte);
    }

    fn emit(&mut self, byte: u8) {
        #[cfg(test)]
        {
            self.a = byte;
        }
        #[cfg(test)]
        self.invoke(self.trace_site, |g| g.output_byte(byte));
        #[cfg(not(test))]
        self.output_byte(byte);
    }

    fn output_byte(&mut self, byte: u8) {
        if self.vdu.at_command_start() && self.ticks > 0 {
            self.presentation += match byte {
                16 => 1_180_000,
                32..=127 => 10400,
                _ => 194,
            };
        }
        self.write(byte);
    }
    fn run_phase(&mut self, phase: Phase) -> Phase {
        #[cfg(test)]
        if self.comparing_reference {
            return Phase::from_address(advance(self, phase.address()));
        }
        native::run(self, phase)
    }

    pub fn clear_keys(&mut self) {
        self.keys.clear();
    }
    pub fn press_key(&mut self, code: u8) {
        self.keys.push(code);
    }
    pub fn submit_name(&mut self, name: String) {
        self.name = Some(name);
    }
    #[must_use]
    pub fn awaiting_name(&self) -> bool {
        self.entering_name() && self.name.is_none()
    }
    pub fn drain_sounds(&mut self) -> impl Iterator<Item = SoundEvent> + '_ {
        self.sounds.drain(..)
    }
    #[must_use]
    pub const fn ticks(&self) -> usize {
        self.ticks
    }
    #[must_use]
    pub const fn step_ms(&self) -> u16 {
        self.step_ms
    }

    pub fn step(&mut self) {
        #[cfg(not(test))]
        self.advance_frame();
        #[cfg(test)]
        self.compare_step();
    }

    fn key_down(&self, key: FixedKey) -> bool {
        self.code_down(key as u8)
    }

    fn scan_keyboard(&mut self) {
        match self.operation() {
            request @ (Request::Key(code) | Request::Modifier(code)) => {
                self.keyboard.pressed = self.code_down(code);
                #[cfg(test)]
                {
                    self.x = if self.keyboard.pressed { 255 } else { 0 };
                }
                if matches!(request, Request::Key(_)) {
                    #[cfg(test)]
                    {
                        self.y = self.x;
                    }
                    self.cycles += 224;
                }
            }
            Request::FirstKey => {
                self.keyboard.selected = self.keys.first().copied().filter(|&code| code != u8::MAX);
                #[cfg(test)]
                {
                    self.x = self.keyboard.selected.unwrap_or(255);
                }
            }
            Request::KeyboardBarrier => {
                #[cfg(test)]
                {
                    if self.a == 172 {
                        self.x = 0;
                        self.y = 0x80;
                    }
                }
            }
            _ => unreachable!(),
        }
    }

    fn code_down(&self, code: u8) -> bool {
        self.keys.contains(&code)
    }

    const fn reset_spawn_clock(&mut self) {
        self.first_update = true;
        self.irq_delay_ms = 0;
    }

    fn read_clock(&mut self, elapsed: u64) -> u16 {
        // OSWORD 3 polls the 100 Hz clock. Busy updates can miss the third interrupt.
        // Work continues between the clock interrupts. A late reset
        // shortens the next wait until an entire centisecond is missed.
        let previous = self.irq_delay_ms;
        let work_ms = wrapping_millis(elapsed * 108 / 200_000) + previous;
        let duration = if self.first_update {
            10
        } else {
            work_ms.max(30)
        };
        self.irq_delay_ms = duration % 10;
        self.first_update = false;
        duration - previous
    }

    fn delay_for(&mut self, units: u8, elapsed: u64) {
        let after_bonus = self.pacing.bonus_audio && units == 3;
        let duration = if after_bonus {
            529
        } else {
            u16::from(units) * 172
        };
        let overhead = if after_bonus { 1074 } else { 1045 };
        let draw = (self.presentation + elapsed * overhead / 1000 + 1000) / CYCLES_PER_MS;
        let ms = duration + wrapping_millis(draw);
        self.step_ms = if after_bonus {
            let base = ms + 9;
            if self.pacing.movement_audio {
                wrapping_millis((u64::from(base) * 1024 + 500) / 1000)
            } else {
                base
            }
        } else {
            ms
        };
        self.pacing.bonus_audio = false;
    }

    const fn advance_bonus(&mut self, elapsed: u64) {
        const BONUS_DENOMINATOR: u64 = 20_000_000;
        let irq = if self.pacing.movement_audio {
            11004
        } else {
            10744
        };
        self.bonus_remainder += elapsed * irq;
        self.step_ms = wrapping_millis(self.bonus_remainder / BONUS_DENOMINATOR);
        self.bonus_remainder %= BONUS_DENOMINATOR;
    }

    fn restore_after_defaults(&mut self) {
        if let Some(keys) = self.initial_keys.take() {
            self.state.bindings = keys.into();
        }
        if let Some(scores) = self.initial_scores.take() {
            self.state.rankings = scores;
        }
    }

    fn sample_shortcuts(&mut self, playing: bool) {
        // Left Shift + F8/F9. Consume presses outside play too.
        let shift = self.key_down(FixedKey::Shift);
        let skip = shift && self.key_down(FixedKey::F8);
        let add_life = shift && self.key_down(FixedKey::F9);
        if playing && skip && !self.shortcuts.level_skip_held {
            self.shortcuts.used_shortcut[GameState::player_slot(self.state.player)] = true;
            self.phase = NextLevel;
        } else if playing
            && add_life
            && !self.shortcuts.add_life_held
            && self.state.lives(self.state.player) < u8::MAX
        {
            self.shortcuts.used_shortcut[GameState::player_slot(self.state.player)] = true;
            #[cfg(test)]
            {
                self.state.extra_life = 1;
            }
            #[cfg(not(test))]
            {
                self.state.extra_life = true;
            }
        }
        self.shortcuts.level_skip_held = skip;
        self.shortcuts.add_life_held = add_life;
    }

    fn age_tones(&mut self, mut elapsed: u16) {
        let queue = &mut self.pacing.tone_queue;
        while let Some(duration) = queue[0] {
            if duration > elapsed {
                queue[0] = Some(duration - elapsed);
                break;
            }
            elapsed -= duration;
            queue[0] = None;
            queue.rotate_left(1);
        }
    }

    fn admit_sound(
        &mut self,
        frame: FrameContext,
        wait_ms: u16,
        note: Note,
    ) -> Result<SoundEvent, u16> {
        let FrameContext {
            start,
            playing,
            bonus,
        } = frame;
        if note.voice() == 0 {
            self.pacing.movement_audio = note.envelope == 1;
            let queue = &mut self.pacing.tone_queue;
            let flush = note.flushes_queue();
            if flush {
                queue.fill(None);
            }
            let Some(slot) = queue.iter_mut().find(|slot| slot.is_none()) else {
                return Err(queue[0].expect("full tone queue"));
            };
            let launch = if flush && playing {
                wrapping_millis((self.cycles - start).div_ceil(CYCLES_PER_MS))
            } else {
                0
            };
            *slot = Some(note.services() * Note::SERVICE_MS + launch);
        }
        let offset = if wait_ms > 0 {
            wait_ms
        } else if playing || bonus {
            wrapping_millis((self.cycles - start).div_ceil(CYCLES_PER_MS))
        } else {
            0
        };
        // The first step begins partway through a MOS clock period.
        Ok(SoundEvent {
            offset_ms: offset + if self.first_update && playing { 3 } else { 0 },
            note,
        })
    }

    fn finish_phase(
        &mut self,
        frame: FrameContext,
        p: Phase,
        wait_ms: u16,
    ) -> std::ops::ControlFlow<()> {
        let FrameContext {
            start,
            playing,
            bonus,
        } = frame;
        if self.phase == StartBonus {
            self.step_ms = wait_ms.max(1);
            self.bonus_remainder = 0;
            self.pacing.bonus_audio = true;
            return std::ops::ControlFlow::Break(());
        }
        // Yield after each bonus sound so individual score
        // changes and flush commands remain visible during the countdown.
        if bonus && ((p == SystemRequest && self.phase == ContinueBonus) || self.phase == NextLevel)
        {
            self.advance_bonus(self.cycles - start);
            return std::ops::ControlFlow::Break(());
        }
        // Delay the first key prompt to match the reference recording.
        if self.phase == AskUp {
            self.prompt_wait = 24;
            return std::ops::ControlFlow::Break(());
        }
        if self.phase == Input {
            if playing && wait_ms != 0 {
                self.step_ms = wait_ms;
            } else if !playing {
                self.step_ms =
                    wrapping_millis(((self.cycles - start + 1000) / CYCLES_PER_MS).max(1));
            }
            self.ticks += 1;
            return std::ops::ControlFlow::Break(());
        }
        let used = self.cycles - start;
        if !playing && used >= FRAME_CYCLES && matches!(p, MenuDelay | KeyboardRequest) {
            self.step_ms = wrapping_millis(((used + self.presentation) / CYCLES_PER_MS).max(30));
            return std::ops::ControlFlow::Break(());
        }
        if used > MAX_STEP_CYCLES
            || (used > FRAME_CYCLES && p == KeyboardRequest && self.key_down(FixedKey::Pause))
        {
            return std::ops::ControlFlow::Break(());
        }
        std::ops::ControlFlow::Continue(())
    }

    fn handle_system_request(&mut self, frame: FrameContext, wait_ms: u16) -> Option<Phase> {
        match self.operation() {
            #[cfg(test)]
            Request::Clock => self.state.clock = 3u16.to_le_bytes(),
            Request::Sound(note) => {
                match self.admit_sound(frame, wait_ms, note) {
                    Ok(event) => self.sounds.push(event),
                    Err(delay) => {
                        self.step_ms = delay;
                        return None;
                    }
                }
                self.cycles += 645;
            }
            Request::Name => {
                let name = self.name.take()?;

                let len = name.len().min(NAME_BYTES);
                let bytes = &name.as_bytes()[..len];
                #[cfg(not(test))]
                {
                    self.accepted_name.fill(b'\r');
                    self.accepted_name[..len].copy_from_slice(bytes);
                }
                #[cfg(test)]
                {
                    self.state.entered_name[..len].copy_from_slice(bytes);
                    self.state.entered_name[len] = 13;
                    self.y = len as u8;
                    self.c = false;
                }
            }
            #[cfg(test)]
            Request::SystemBarrier => {}
            _ => unreachable!(),
        }
        Some(self.after_request())
    }

    fn handle_delay(&mut self, start: u64) {
        // Active sound envelopes extend the wait.
        let Request::DelayFor(units) = self.operation() else {
            unreachable!()
        };
        self.delay_for(units, self.cycles - start);
        #[cfg(test)]
        {
            self.x = 0;
            self.y = 0;
            self.state.counter = 0;
            self.nz(0);
        }
        self.phase = self.after_request();
    }
    fn advance_frame(&mut self) {
        #[cfg(test)]
        let native_delay = !self.comparing_reference;
        #[cfg(not(test))]
        let native_delay = true;
        // MOS serialises non-flushing notes. Keep simulation independent of audio output.
        let elapsed = self.step_ms;
        self.step_ms = 30;
        self.age_tones(elapsed);
        if self.prompt_wait > 0 {
            self.prompt_wait -= 1;
            return;
        }
        let start = self.cycles;
        let playing = self.phase == Input;
        self.sample_shortcuts(playing);
        let bonus = matches!(self.phase, StartBonus | ContinueBonus);
        let frame = FrameContext {
            start,
            playing,
            bonus,
        };
        let mut wait_ms = 0;
        self.presentation = 0;
        loop {
            let p = self.phase;
            if p == ChoosePlayers {
                self.shortcuts.used_shortcut.fill(false);
            }
            // Restore saved keys after seeding the defaults. Jump is committed last.
            if p == FirstEnvelope {
                self.restore_after_defaults();
            }
            #[cfg(test)]
            if self.comparing_reference && p == SaveJump {
                self.pending_saves.keys = true;
            }
            // Publish only after the entire name has been copied.
            if p == CommitScore {
                self.pending_saves.scores = true;
            }

            #[cfg(test)]
            self.before_phase(p);
            if p == ReadClock {
                wait_ms = self.read_clock(self.cycles - start);
            }
            if p == Spawn {
                self.reset_spawn_clock();
            }
            #[cfg(test)]
            if self.comparing_reference {
                self.request = self.interpreter_request();
            }
            self.phase = match p {
                MenuDelay if native_delay => {
                    let limit = if playing {
                        MAX_STEP_CYCLES + 1
                    } else {
                        FRAME_CYCLES
                    };
                    let budget = limit.saturating_sub(self.cycles - start);
                    native::advance_delay(self, budget)
                }
                // Ranking inserts the score before asking for a name.
                EnterScore
                    if self.shortcuts.used_shortcut[GameState::player_slot(self.state.player)] =>
                {
                    ShowRanking
                }
                Configured => Initialise,
                // Sound interrupts
                // extend this to 172 ms in the 3 and 20 unit reference waits.
                Delay => {
                    self.handle_delay(start);
                    return;
                }
                #[cfg(test)]
                DisplayByte => {
                    self.output_byte(self.a);
                    self.after_request()
                }
                KeyboardRequest => {
                    self.scan_keyboard();
                    self.after_request()
                }
                SystemRequest => {
                    let Some(next) = self.handle_system_request(frame, wait_ms) else {
                        return;
                    };
                    next
                }
                #[cfg(test)]
                NextKey if self.comparing_reference && self.desktop_keyboard && self.y == 0 => {
                    self.state.work[2] = 0;
                    self.run_phase(p)
                }
                _ => self.run_phase(p),
            };
            if self.finish_phase(frame, p, wait_ms).is_break() {
                return;
            }
        }
    }
}

#[cfg(test)]
#[path = "../tests/game/regression.rs"]
mod regression;
