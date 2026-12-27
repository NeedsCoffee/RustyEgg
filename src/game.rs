#[test]
fn native_assets_match_source() {
    let image = include_bytes!("../assets/data.bin");
    for (i, layout) in assets::LAYOUTS.iter().enumerate() {
        let entry = 3264 + i * 2;
        let start = usize::from(layout.address);
        assert_eq!(layout.address.to_le_bytes(), image[entry..entry + 2]);
        let bytes = layout.original_bytes();
        assert_eq!(bytes, &image[start..start + bytes.len()]);
    }
    for (i, sprite) in assets::SPRITES.iter().enumerate() {
        let entry = 0x1100 + (i + 1) * 4;
        let start = usize::from(sprite.address);
        assert_eq!(sprite.address.to_le_bytes(), image[entry + 2..entry + 4]);
        assert_eq!(sprite.stride * 8, usize::from(image[entry]));
        assert_eq!(
            sprite.rows.len(),
            sprite.stride * usize::from(image[entry + 1])
        );
        assert_eq!(sprite.rows, &image[start..start + sprite.rows.len()]);
    }
    let game = Game::boot();
    assert_eq!(&game.state[0xc98..0xcb0], &image[0xc98..0xcb0]);
    assert_eq!(assets::DEATH_NOTES.as_flattened(), &image[0x2fb1..0x2fd1]);
    assert_eq!(assets::PALETTE, image[11133..11149]);
}

pub use ranking::{Ranking, Score};
pub type HighScores = [Ranking; 10];

/// Mutable progress for the active player, without exposing the whole engine.
pub struct PlayerProgress<'a> {
    pub lives: &'a mut u8,
    pub score: &'a mut [u8; 8],
    pub dead: &'a mut u8,
}

#[derive(Clone)]
#[cfg_attr(test, derive(PartialEq))]
pub struct Game {
    desktop_keyboard: bool,
    level_skip_held: bool,
    add_life_held: bool,
    used_shortcut: [bool; 4],
    cycles: u64,
    presentation: u64,
    pub step_ms: u16,
    first_update: bool,
    irq_delay_ms: u16,
    bonus_remainder: u64,
    movement_audio: bool,
    bonus_audio: bool,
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
    request: Request,
    key_pressed: bool,
    scanned_key: Option<u8>,
    name_rank: u8,
    death_remaining: u8,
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
    tone_queue: std::collections::VecDeque<u16>,
    pub sounds: Vec<SoundEvent>,
    vdu: Vec<u8>,
    cursor: (usize, usize),
    ink: u8,
    bounds: (usize, usize, usize, usize),
    pub name: Option<String>,
    initial_scores: Option<HighScores>,
    scores_changed: bool,
    initial_keys: Option<[u8; 5]>,
    keys_changed: bool,
    #[cfg(test)]
    transitions: bool,
    #[cfg(test)]
    late: Option<(usize, usize)>,
    prompt_wait: u8,
    pub ticks: usize,
}
mod assets;
mod board;
mod hen;
mod input;
mod native;
mod phase;
mod player;
mod ranking;
mod rng;
mod schedule;
mod state;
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
    pub fn voice(self) -> usize {
        3 - usize::from(self.channel & 3)
    }
    pub fn flushes_queue(self) -> bool {
        self.channel & 16 != 0
    }

    pub fn command(self) -> [u8; 8] {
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
    KeyTable,
    #[cfg(test)]
    Clock,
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
    include!("logic.rs");
    pub(super) fn run(game: &mut Game, block: u16) -> u16 {
        advance(game, block)
    }
}

#[test]
fn compact_blocks_match_original() {
    let mut seed = 0x2943u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    assert_eq!(BLOCKS.len(), 676);
    for flags in 0..8 {
        let mut state = Game::boot();
        for byte in state.state.iter_mut() {
            *byte = next();
        }
        // Keep indirect addresses and stacked return addresses in range.
        for byte in &mut state.state[..0x300] {
            *byte = (*byte).min(254);
        }
        state.c = flags & 1 != 0;
        state.z = flags & 2 != 0;
        state.n = flags & 4 != 0;
        for &(block, _) in BLOCKS {
            state.a = next();
            state.x = next();
            state.y = next();
            state.sp = next();
            let mut expected = state.clone();
            let mut actual = state.clone();
            let want = original::run(&mut expected, block);
            let got = advance(&mut actual, block);
            let registers = |g: &Game| (g.a, g.x, g.y, g.sp, g.c, g.z, g.n, g.cycles);
            assert_eq!(
                (got, registers(&actual)),
                (want, registers(&expected)),
                "block {block:04x}, flags {flags}"
            );
            assert!(
                actual.state == expected.state,
                "RAM after block {block:04x}, flags {flags}"
            );
        }
    }
}

impl Game {
    pub fn desktop() -> Self {
        Self {
            desktop_keyboard: true,
            ..Self::boot()
        }
    }
    pub fn player_progress_mut(&mut self) -> PlayerProgress<'_> {
        let state = &mut *self.state;
        PlayerProgress {
            #[cfg(test)]
            lives: &mut state.lives[usize::from(state.player)],
            #[cfg(not(test))]
            lives: &mut state.records[usize::from(state.player)].lives,
            score: &mut state.score.digits,
            dead: &mut state.dead,
        }
    }

    pub fn rankings(&self) -> &HighScores {
        &self.state.rankings
    }

    pub fn screen(&self) -> &[u8; 20480] {
        &self.state.screen
    }
    pub fn key_character(&self, code: u8) -> u8 {
        self.state
            .keyboard
            .get(usize::from(code))
            .copied()
            .unwrap_or_default()
    }
    pub fn binding(&self, index: usize) -> u8 {
        !self.state.bindings[index]
    }
    pub fn boot() -> Self {
        let mut state = bytemuck::allocation::zeroed_box::<GameState>();
        #[cfg(test)]
        state[..0x3000].copy_from_slice(include_bytes!("../assets/data.bin"));
        state.drift = 8;
        // A hen-free round retains the initial horizontal positions.
        for (index, x) in [10, 9].into_iter().enumerate() {
            state.set_hen(
                index,
                hen::Hen {
                    x,
                    ..state.hen(index)
                },
            );
        }
        state.keyboard = *include_bytes!("../assets/keys.bin");
        Self {
            desktop_keyboard: false,
            level_skip_held: false,
            add_life_held: false,
            used_shortcut: [false; 4],
            cycles: 0,
            presentation: 0,
            step_ms: 30,
            first_update: true,
            irq_delay_ms: 0,
            bonus_remainder: 0,
            movement_audio: false,
            bonus_audio: false,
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
            request: Request::None,
            key_pressed: false,
            scanned_key: None,
            name_rank: 0,
            death_remaining: 0,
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
            tone_queue: Default::default(),
            sounds: vec![],
            vdu: vec![],
            cursor: (0, 0),
            ink: 7,
            bounds: (0, 0, 159, 255),
            name: None,
            initial_scores: None,
            scores_changed: false,
            initial_keys: None,
            keys_changed: false,
            #[cfg(test)]
            transitions: false,
            #[cfg(test)]
            late: None,
            prompt_wait: 0,
            ticks: 0,
        }
    }
    pub fn restore_keys_on_boot(&mut self, keys: [u8; 5]) {
        self.initial_keys = Some(keys);
    }
    pub fn take_completed_keys(&mut self) -> Option<[u8; 5]> {
        std::mem::take(&mut self.keys_changed)
            .then(|| std::array::from_fn(|i| !self.state.bindings[i]))
    }
    pub fn restore_scores_on_boot(&mut self, scores: HighScores) {
        self.initial_scores = Some(scores);
    }
    pub fn take_completed_scores(&mut self) -> Option<&HighScores> {
        std::mem::take(&mut self.scores_changed).then_some(&self.state.rankings)
    }
    pub fn entering_name(&self) -> bool {
        matches!(self.request, Request::Name)
    }
    pub fn echo_name(&mut self, text: &str) {
        let cursor = self.cursor;
        for byte in text.bytes().chain(std::iter::repeat(b' ')).take(8) {
            self.write(byte);
        }
        self.cursor = cursor;
    }
    #[cfg(test)]
    fn nz(&mut self, v: u8) -> u8 {
        self.n = v >= 128;
        self.z = v == 0;
        v
    }
    #[cfg(test)]
    fn store(&mut self, address: usize, value: u8) {
        self.state[address] = value;
    }
    #[cfg(test)]
    fn compare(&mut self, a: u8, b: u8) {
        self.c = a >= b;
        self.nz(a.wrapping_sub(b));
    }
    #[cfg(test)]
    fn add(&mut self, v: u8) {
        let sum = self.a as u16 + v as u16 + self.c as u16;
        self.c = sum > 255;
        self.a = self.nz(sum as u8);
    }
    #[cfg(test)]
    fn shift(&mut self, v: u8, right: bool, rotate: bool) -> u8 {
        let carry = rotate && self.c;
        self.c = if right { v & 1 != 0 } else { v >= 128 };
        self.nz(if right { v >> 1 } else { v << 1 | carry as u8 })
    }
    #[cfg(test)]
    fn ptr(&self, i: usize) -> usize {
        self.state[i] as usize + 256 * self.state[i + 1] as usize
    }
    #[cfg(test)]
    fn trace_call(&mut self, next: Phase) {
        self.continuations.push(next);
        self.call(next.address() - 1);
    }

    fn transition(&mut self, next: Phase, cycles: u64) -> Phase {
        self.cycles += cycles;
        #[cfg(test)]
        {
            let expected = self.continuations.pop().unwrap();
            assert_eq!(self.resume(), expected.address());
            if expected == TestReturn {
                assert_eq!(next, PlayFootstep);
                return expected;
            }
            assert_eq!(next, expected);
        }
        next
    }

    fn after_request<const REFERENCE: bool>(&mut self) -> Phase {
        #[cfg(test)]
        if REFERENCE {
            return Phase::from_address(self.resume());
        }
        let next = self
            .pending
            .host
            .take()
            .expect("missing host response phase");
        self.transition(next, 0)
    }

    fn exit_attract_mode(&mut self) {
        self.pending.menu = None;
        #[cfg(test)]
        {
            debug_assert_eq!(self.continuations.first(), Some(&Phase::ChoosePlayers));
            self.continuations.truncate(1);
            self.x = self.nz(self.state.menu_depth);
            self.sp = self.x;
        }
    }

    // Decode the independent interpreter's stack for full-state comparison.
    #[cfg(test)]
    fn restore_continuations(&mut self) {
        self.continuations.clear();
        self.pending = phase::Pending::default();
        for pair in self.state[257 + usize::from(self.sp)..512].rchunks_exact(2) {
            let next = Phase::from_address(u16::from_le_bytes([pair[0], pair[1]]) + 1);
            self.pending.restore_destination(next);
            self.continuations.push(next);
        }
    }

    #[cfg(test)]
    fn push(&mut self, b: u8) {
        self.state[256 + self.sp as usize] = b;
        self.sp = self.sp.wrapping_sub(1);
    }
    #[cfg(test)]
    fn pop(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.state[256 + self.sp as usize]
    }
    // Preserve the stack bytes visible in the BBC RAM snapshot. Synchronous
    // calls return through Rust and never consult the saved address.
    #[cfg(test)]
    fn invoke<T>(&mut self, address: u16, routine: impl FnOnce(&mut Self) -> T) -> T {
        self.call(address);
        let output = routine(self);
        self.sp = self.sp.wrapping_add(2);
        output
    }
    #[inline(never)]
    #[cfg(test)]
    fn call(&mut self, v: u16) {
        self.push((v >> 8) as u8);
        self.push(v as u8);
    }
    #[cfg(test)]
    fn resume(&mut self) -> u16 {
        let lo = self.pop();
        u16::from_le_bytes([lo, self.pop()]) + 1
    }
    fn write(&mut self, b: u8) {
        self.vdu.push(b);
        let v = &self.vdu;
        let len = match v[0] {
            17 | 22 => 2,
            18 | 31 => 3,
            19 | 25 => 6,
            23 => 10,
            24 => 9,
            28 | 29 => 5,
            _ => 1,
        };
        if v.len() < len {
            return;
        }
        match v[0] {
            22 | 26 => {
                self.bounds = (0, 0, 159, 255);
                if v[0] == 22 {
                    self.state.screen.fill(0);
                }
            }
            24 => {
                let coord = |i| u16::from_le_bytes([v[i], v[i + 1]]) as usize;
                self.bounds = (
                    coord(1) / 8,
                    255 - coord(7) / 4,
                    coord(5) / 8,
                    255 - coord(3) / 4,
                );
            }
            16 => {
                let (left, top, right, bottom) = self.bounds;
                for y in top..=bottom {
                    let base = y / 8 * 640 + y % 8;
                    for x in left / 2..=right / 2 {
                        self.state.screen[base + x * 8] = 0;
                    }
                }
            }
            18 => self.ink = v[2],
            25 => {
                self.cursor = (
                    (v[2] as usize + 256 * v[3] as usize) / 8,
                    255 - (v[4] as usize + 256 * v[5] as usize) / 4,
                )
            }
            13 => self.cursor.0 = 0,
            10 => self.cursor.1 += 8,
            32..=127 => {
                let font = include_bytes!("../assets/font.bin");
                let (x, y) = self.cursor;
                for r in 0..8 {
                    for k in 0..8 {
                        if x + k >= 160 || y + r >= 256 {
                            continue;
                        }
                        let offset = (y + r) / 8 * 640 + (x + k) / 2 * 8 + (y + r) % 8;
                        let mask = 0xaa >> ((x + k) % 2);
                        let mut ink = 0;
                        if font[(b as usize - 32) * 8 + r] & (128 >> k) != 0 {
                            for i in 0..4 {
                                ink |= ((self.ink >> i) & 1) << (2 * i + 1);
                            }
                        }
                        self.state.screen[offset] =
                            (self.state.screen[offset] & !mask) | (ink >> ((x + k) % 2));
                    }
                }
                self.cursor.0 += 8;
            }
            _ => {}
        }
        self.vdu.clear();
    }

    #[cfg(test)]
    fn display_byte(&mut self) {
        self.output_byte(self.a);
    }

    fn emit(&mut self, #[cfg(test)] call: u16, byte: u8) {
        #[cfg(test)]
        {
            self.a = byte;
        }
        #[cfg(test)]
        self.invoke(call, |g| g.output_byte(byte));
        #[cfg(not(test))]
        self.output_byte(byte);
    }

    fn output_byte(&mut self, byte: u8) {
        if self.vdu.is_empty() && self.ticks > 0 {
            self.presentation += match byte {
                16 => 1180000,
                32..=127 => 10400,
                _ => 194,
            };
        }
        self.write(byte);
    }
    fn run_phase<const REFERENCE: bool>(&mut self, phase: Phase) -> Phase {
        #[cfg(test)]
        if REFERENCE {
            return Phase::from_address(advance(self, phase.address()));
        }
        native::run(self, phase)
    }

    pub fn step(&mut self) {
        #[cfg(test)]
        let mut reference = self.clone();
        self.step_inner::<false>();
        #[cfg(test)]
        {
            reference.step_inner::<true>();
            let state = |g: &Game| {
                (
                    g.phase,
                    g.a,
                    g.x,
                    g.y,
                    g.sp,
                    g.c,
                    g.n,
                    g.z,
                    g.cycles,
                    g.step_ms,
                    g.ticks,
                    g.presentation,
                )
            };
            assert_eq!(
                state(self),
                state(&reference),
                "native divergence at tick {}",
                self.ticks
            );
            if let Some(i) = self
                .state
                .iter()
                .zip(reference.state.iter())
                .position(|(x, y)| x != y)
            {
                panic!(
                    "RAM {i:04x} at tick {} native {} reference {}",
                    self.ticks, self.state[i], reference.state[i]
                );
            }
            assert_eq!(
                self.request, reference.request,
                "service request at {:?}",
                self.phase
            );
            assert_eq!(
                self.menu_ticks, reference.menu_ticks,
                "menu timer at {:?}",
                self.phase
            );
            assert_eq!(
                (self.key_pressed, self.scanned_key),
                (reference.key_pressed, reference.scanned_key),
                "key result at {:?}",
                self.phase
            );
            assert_eq!(
                self.binding_index, reference.binding_index,
                "binding index at {:?}",
                self.phase
            );
            let pending = |g: &Game| {
                (
                    g.name_rank,
                    g.death_remaining,
                    g.attract_wait,
                    g.player_polls,
                    g.candidate,
                    g.conflicts,
                )
            };
            assert_eq!(
                pending(self),
                pending(&reference),
                "pending values at {:?}",
                self.phase
            );
            assert_eq!(self.continuations, reference.continuations);
            assert_eq!(self.sounds, reference.sounds);
            assert_eq!(self.tone_queue, reference.tone_queue);
            assert_eq!(self.cursor, reference.cursor);
            assert_eq!(self.vdu, reference.vdu);
            assert!(
                *self == reference,
                "remaining game state at tick {}",
                self.ticks
            );
        }
    }
    // Translate the independent interpreter state only at the host boundary.
    #[cfg(test)]
    fn interpreter_request(&self) -> Request {
        let addr = usize::from(u16::from_le_bytes([self.x, self.y]));
        match (self.phase, self.a) {
            (Delay, units) => Request::DelayFor(units),
            (KeyboardRequest, 129) => Request::Key(!self.x),
            (KeyboardRequest, 121) => Request::Modifier(self.x & 127),
            (KeyboardRequest, 122) => Request::FirstKey,
            (KeyboardRequest, 172) => Request::KeyTable,
            (SystemRequest, 3) => Request::Clock,
            (SystemRequest, 7) => Request::Sound(Note::from_command(&self.state[addr..addr + 8])),
            (SystemRequest, 0) => Request::Name,
            _ => Request::None,
        }
    }

    fn step_inner<const REFERENCE: bool>(&mut self) {
        self.advance_frame::<REFERENCE>();
        #[cfg(test)]
        if REFERENCE {
            self.restore_scheduler();
        }
    }

    // Reconstruct only the values live across a yield. At a partial menu
    // delay the high byte decrements when the low byte reaches zero.
    #[cfg(test)]
    fn restore_scheduler(&mut self) {
        self.restore_continuations();
        let waiting_for = |phase| self.phase == phase || self.continuations.contains(&phase);
        self.name_rank = if [FlushKeys, DisableEscape, ReadName, CopyName]
            .into_iter()
            .any(waiting_for)
        {
            self.state.index
        } else {
            0
        };
        self.death_remaining = if waiting_for(NextNote) {
            self.state.counter
        } else {
            0
        };
        self.attract_wait = if [ScoreWait, KeyWait, ScoreDemoWait, KeyDemoWait]
            .into_iter()
            .any(waiting_for)
        {
            self.state.counter
        } else {
            0
        };
        self.player_polls = if [
            PollPlayers,
            OnePlayer,
            TwoPlayers,
            ThreePlayers,
            FourPlayers,
        ]
        .into_iter()
        .any(waiting_for)
        {
            let [low, high] = [self.state.work[0], self.state.work[1]];
            u16::from_le_bytes([low, high - u8::from(low != 0)])
        } else {
            0
        };
        self.candidate = if matches!(
            self.phase,
            CompareKey
                | NextKey
                | AcceptBinding
                | SaveUp
                | SaveDown
                | SaveLeft
                | SaveRight
                | SaveJump
        ) {
            self.state.index
        } else {
            0
        };
        self.conflicts = if matches!(self.phase, CompareKey | NextKey) {
            [self.state.work[2], self.state.work[3]]
        } else {
            [0; 2]
        };
        self.request = self.interpreter_request();
        self.menu_ticks = 0;
        self.binding_index = 0;
        self.key_pressed = false;
        self.scanned_key = None;
        if self.phase == MenuDelay {
            self.menu_ticks =
                u16::from_le_bytes([self.x, self.y.wrapping_sub(u8::from(self.x != 0))])
                    .wrapping_neg();
        }
        if matches!(self.phase, CompareKey | NextKey) {
            self.binding_index = self.y;
        }
        if matches!(
            self.phase,
            CheckShift
                | CheckControl
                | CheckStart
                | CheckRedefine
                | CheckPause
                | CheckResume
                | CheckQuit
                | ApplyBinding
                | OnePlayer
                | TwoPlayers
                | ThreePlayers
                | FourPlayers
        ) {
            self.key_pressed = self.x != 0;
        } else if matches!(self.phase, ValidateBinding | CheckKeyboard) {
            self.scanned_key = (self.x != u8::MAX).then_some(self.x);
        }
    }

    fn advance_frame<const REFERENCE: bool>(&mut self) {
        const FRAME_CYCLES: u64 = 60_000;
        const MAX_STEP_CYCLES: u64 = 3_000_000;
        // MOS serialises non-flushing notes. Keep simulation independent of audio output.
        let mut elapsed = self.step_ms;
        self.step_ms = 30;
        while let Some(duration) = self.tone_queue.front_mut() {
            if *duration > elapsed {
                *duration -= elapsed;
                break;
            }
            elapsed -= *duration;
            self.tone_queue.pop_front();
        }
        if self.prompt_wait > 0 {
            self.prompt_wait -= 1;
            return;
        }
        let start = self.cycles;
        let playing = self.phase == Input;
        // Left Shift + F8/F9. Consume presses outside play too.
        let shift = self.keys.contains(&0);
        let skip = shift && self.keys.contains(&0x76);
        let add_life = shift && self.keys.contains(&0x77);
        if playing && skip && !self.level_skip_held {
            self.used_shortcut[usize::from(self.state.player)] = true;
            self.phase = NextLevel;
        } else if playing
            && add_life
            && !self.add_life_held
            && self.state.lives(self.state.player) < u8::MAX
        {
            self.used_shortcut[usize::from(self.state.player)] = true;
            #[cfg(test)]
            {
                self.state.extra_life = 1;
            }
            #[cfg(not(test))]
            {
                self.state.extra_life = true;
            }
        }
        self.level_skip_held = skip;
        self.add_life_held = add_life;
        let bonus = matches!(self.phase, StartBonus | ContinueBonus);
        let mut wait_ms = 0;
        self.presentation = 0;
        loop {
            let p = self.phase;
            if p == ChoosePlayers {
                self.used_shortcut.fill(false);
            }
            // Restore saved keys after seeding the defaults. Jump is committed last.
            if p == FirstEnvelope
                && let Some(keys) = self.initial_keys.take()
            {
                self.state.bindings = keys.map(|k| !k);
            }
            #[cfg(test)]
            if REFERENCE && p == SaveJump {
                self.keys_changed = true;
            }
            // Save the table only after the entire name is copied.
            if p == FirstEnvelope
                && let Some(scores) = self.initial_scores.take()
            {
                self.state.rankings = scores;
            }
            if p == CommitScore {
                self.scores_changed = true;
            }

            #[cfg(test)]
            if matches!(p, ScoreInstructions | StartTimeout | Ready) && self.ticks == 0 {
                let p = p.address();
                let expected = std::fs::read(format!("tests/fixtures/menu-{p:x}.bin")).unwrap();
                let errors: Vec<_> = self.state[0x3000..0x8000]
                    .iter()
                    .zip(expected)
                    .enumerate()
                    .filter(|(_, (a, b))| **a != *b)
                    .collect();
                assert!(
                    errors.is_empty(),
                    "{p:x} {} differences {:?}",
                    errors.len(),
                    &errors[..errors.len().min(8)]
                );
            }
            #[cfg(test)]
            if self.transitions {
                if p == CheckDeath && self.ticks == 1 {
                    self.state[0x4f] = 1;
                }
                if p == CheckLevel && self.ticks >= 2 {
                    self.state[0x39] = 0;
                    self.state[0x3d] = 1;
                }
            }
            #[cfg(test)]
            if let Some((section, age)) = self.late.as_mut() {
                match p {
                    StartLevel => {
                        if let Some(&level) = [8, 16, 24, 32, 255].get(*section) {
                            self.state[0x50] = level;
                        }
                        *section += 1;
                        *age = 0;
                    }
                    MovePlayer | Move if (p == MovePlayer) == REFERENCE => {
                        *age += 1;
                        self.state[0x60] = match *age {
                            0..40 => 1,
                            40..60 => 17,
                            _ => 2,
                        };
                    }
                    CheckDeath if *age >= 100 && *section <= 4 => self.state[0x4f] = 1,
                    CheckLevel if *section == 5 => {
                        self.state[0x39] = 0;
                        self.state[0x3d] = 1;
                    }
                    _ => {}
                }
            }
            if p == ReadClock {
                // OSWORD 3 polls the 100 Hz clock. Busy updates can miss the third interrupt.
                // Work continues between the clock interrupts. A late reset
                // shortens the next wait until an entire centisecond is missed.
                let previous = self.irq_delay_ms;
                let work_ms = ((self.cycles - start) * 108 / 200000) as u16 + previous;
                let duration = if self.first_update {
                    10
                } else {
                    work_ms.max(30)
                };
                self.irq_delay_ms = duration % 10;
                wait_ms = duration - previous;
                self.first_update = false;
            }
            if p == Spawn {
                self.first_update = true;
                self.irq_delay_ms = 0;
            }
            #[cfg(test)]
            if REFERENCE {
                self.request = self.interpreter_request();
            }
            self.phase = match p {
                MenuDelay if !REFERENCE => {
                    let limit = if playing {
                        MAX_STEP_CYCLES + 1
                    } else {
                        FRAME_CYCLES
                    };
                    let budget = limit.saturating_sub(self.cycles - start);
                    native::advance_delay(self, budget)
                }
                // Ranking inserts the score before asking for a name.
                EnterScore if self.used_shortcut[usize::from(self.state.player)] => ShowRanking,
                Configured => Initialise,
                // Sound interrupts
                // extend this to 172 ms in the 3 and 20 unit reference waits.
                Delay => {
                    // Active sound envelopes extend the wait.
                    let Request::DelayFor(units) = std::mem::take(&mut self.request) else {
                        unreachable!()
                    };
                    let after_bonus = self.bonus_audio && units == 3;
                    let duration = if after_bonus {
                        529
                    } else {
                        u16::from(units) * 172
                    };
                    let overhead = if after_bonus { 1074 } else { 1045 };
                    let draw =
                        (self.presentation + (self.cycles - start) * overhead / 1000 + 1000) / 2000;
                    let ms = duration + draw as u16;
                    self.step_ms = if after_bonus {
                        let base = ms + 9;
                        if self.movement_audio {
                            ((u64::from(base) * 1024 + 500) / 1000) as u16
                        } else {
                            base
                        }
                    } else {
                        ms
                    };
                    self.bonus_audio = false;
                    #[cfg(test)]
                    {
                        self.x = 0;
                        self.y = 0;
                    }
                    #[cfg(test)]
                    {
                        self.state.counter = 0;
                    }
                    #[cfg(test)]
                    self.nz(0);
                    self.phase = self.after_request::<REFERENCE>();
                    return;
                }
                #[cfg(test)]
                DisplayByte => {
                    self.output_byte(self.a);
                    self.after_request::<REFERENCE>()
                }
                KeyboardRequest => {
                    match std::mem::take(&mut self.request) {
                        request @ (Request::Key(code) | Request::Modifier(code)) => {
                            self.key_pressed = self.keys.contains(&code);
                            #[cfg(test)]
                            {
                                self.x = if self.key_pressed { 255 } else { 0 };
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
                            self.scanned_key =
                                self.keys.first().copied().filter(|&code| code != u8::MAX);
                            #[cfg(test)]
                            {
                                self.x = self.scanned_key.unwrap_or(255);
                            }
                        }
                        Request::KeyTable => {
                            #[cfg(test)]
                            {
                                self.x = 0;
                                self.y = 0x80;
                            }
                        }
                        Request::None => {}
                        _ => unreachable!(),
                    }
                    self.after_request::<REFERENCE>()
                }
                SystemRequest => {
                    match self.request {
                        #[cfg(test)]
                        Request::Clock => {
                            #[cfg(test)]
                            {
                                self.state.clock = 3u16.to_le_bytes();
                            }
                        }
                        Request::Sound(note) => {
                            if note.voice() == 0 {
                                self.movement_audio = note.envelope == 1;
                                if note.flushes_queue() {
                                    self.tone_queue.clear();
                                }
                                if self.tone_queue.len() >= 6 {
                                    self.step_ms = self.tone_queue[0];
                                    return;
                                }
                                let flush = note.flushes_queue();
                                let launch = if flush && playing {
                                    (self.cycles - start).div_ceil(2000) as u16
                                } else {
                                    0
                                };
                                self.tone_queue.push_back(
                                    note.duration as u16 * 50 + launch - if flush { 10 } else { 0 },
                                );
                            }
                            let offset = if wait_ms > 0 {
                                wait_ms
                            } else if playing || bonus {
                                (self.cycles - start).div_ceil(2000) as u16
                            } else {
                                0
                            };
                            // The first step begins partway through a MOS clock period.
                            self.sounds.push(SoundEvent {
                                offset_ms: offset
                                    + if self.first_update && playing { 3 } else { 0 },
                                note,
                            });
                            self.cycles += 645;
                        }
                        Request::Name => {
                            let Some(name) = self.name.take() else { return };

                            let len = name.len().min(8);
                            self.state.entered_name[..len].copy_from_slice(&name.as_bytes()[..len]);
                            self.state.entered_name[len] = 13;
                            #[cfg(test)]
                            {
                                self.y = len as u8;
                                self.c = false;
                            }
                        }
                        Request::None => {}
                        _ => unreachable!(),
                    }
                    self.request = Request::None;
                    self.after_request::<REFERENCE>()
                }
                #[cfg(test)]
                NextKey if REFERENCE && self.desktop_keyboard && self.y == 0 => {
                    self.state.work[2] = 0;
                    self.run_phase::<REFERENCE>(p)
                }
                _ => self.run_phase::<REFERENCE>(p),
            };
            if self.phase == StartBonus {
                self.step_ms = wait_ms.max(1);
                self.bonus_remainder = 0;
                self.bonus_audio = true;
                return;
            }
            // Yield after each bonus sound so individual score
            // changes and flush commands remain visible during the countdown.
            if bonus
                && ((p == SystemRequest && self.phase == ContinueBonus) || self.phase == NextLevel)
            {
                let irq = if self.movement_audio { 11004 } else { 10744 };
                self.bonus_remainder += (self.cycles - start) * irq;
                self.step_ms = (self.bonus_remainder / 20000000) as u16;
                self.bonus_remainder %= 20000000;
                return;
            }
            // Delay the first key prompt to match the reference recording.
            if self.phase == AskUp {
                self.prompt_wait = 24;
                return;
            }
            if self.phase == Input {
                if playing && wait_ms != 0 {
                    self.step_ms = wait_ms;
                } else if !playing {
                    self.step_ms = ((self.cycles - start + 1000) / 2000).max(1) as u16;
                }
                self.ticks += 1;
                return;
            }
            let used = self.cycles - start;
            if !playing && used >= FRAME_CYCLES && matches!(p, MenuDelay | KeyboardRequest) {
                self.step_ms = ((used + self.presentation) / 2000).max(30) as u16;
                return;
            }
            if used > MAX_STEP_CYCLES
                || (used > FRAME_CYCLES && p == KeyboardRequest && self.keys.contains(&0x54))
            {
                return;
            }
        }
    }
}
#[test]
fn replay() {
    check_replay(false);
}
#[test]
fn transitions() {
    check_replay(true);
}
#[cfg(test)]
fn check_replay(transitions: bool) {
    let data = std::fs::read(if transitions {
        "tests/fixtures/transitions.bin"
    } else {
        "tests/fixtures/game.bin"
    })
    .unwrap();
    let mut g = Game::boot();
    g.transitions = transitions;
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    assert_eq!(g.ticks, 1, "{:?}", g.phase);
    let count = if transitions { 35 } else { 356 };
    assert_eq!(data.len(), count * 21584);
    let times: Vec<_> = include_str!("../tests/fixtures/audio.csv")
        .lines()
        .filter(|l| l.starts_with("tick,"))
        .map(|l| l.split(",").nth(2).unwrap().parse::<u64>().unwrap())
        .collect();
    let mut elapsed_ms = 0u64;
    for (i, f) in data.as_chunks::<21584>().0.iter().enumerate() {
        if !transitions {
            let diff = (elapsed_ms * 500).abs_diff(times[i]);
            assert!(
                diff <= 1500,
                "tick {i} timed at {elapsed_ms} ms, error {diff} samples"
            );
        }
        let actual = [
            &g.state[32..112],
            &g.state[1024..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        let diff: Vec<_> = actual
            .iter()
            .zip(f)
            .enumerate()
            .filter(|(j, (a, b))| (*j < 120 || *j >= 592) && a != b)
            .take(12)
            .collect();
        assert!(diff.is_empty(), "tick {i} {diff:?}");
        let key = match i + 1 {
            0..35 => 1,
            35..55 => 17,
            55..90 => 2,
            90..150 => 10,
            150..240 => 1,
            _ => 10,
        };
        if i + 1 < count {
            g.keys.clear();
            for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
                if !transitions && key & (1 << j) != 0 {
                    g.keys.push(k);
                }
            }
            for _ in 0..500 {
                g.step();
                elapsed_ms += u64::from(g.step_ms);

                if g.ticks == i + 2 {
                    break;
                }
            }
            assert_eq!(g.ticks, i + 2);
        }
    }
    if transitions {
        return;
    }
    assert_eq!(
        g.sounds
            .iter()
            .flat_map(|event| event.note.command())
            .collect::<Vec<_>>(),
        include_bytes!("../tests/fixtures/sounds.bin").as_slice()
    );
}

#[test]
fn high_score_entry() {
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    g.keys.clear();
    g.state[0x20] = 1;
    g.state[0x28] = 9;
    g.state[0x4f] = 1;
    for _ in 0..500 {
        g.step();
        if g.entering_name() {
            break;
        }
    }
    assert!(g.entering_name());
    let before = g.state[0x3000..0x8000].to_vec();
    g.echo_name("RUSTY");
    assert!(g.state[0x3000..0x8000] != before);
    g.name = Some("RUSTY".into());
    g.step();
    assert_eq!(&g.state[0x438..0x440], b"RUSTY   ");
}

#[test]
fn four_player_rotation() {
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x12] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    assert_eq!(g.state[0x5e], 4);
    g.keys.clear();
    for player in 0..4 {
        assert_eq!(g.state[0x5d], player);
        g.state[0x4f] = 1;
        let tick = g.ticks;
        for _ in 0..500 {
            g.step();
            if g.ticks > tick {
                break;
            }
        }
        assert_eq!(g.ticks, tick + 1);
    }
    assert_eq!(g.state[0x5d], 0);
    assert_eq!(&g.state[0x20..0x24], &[4; 4]);
}

#[test]
fn pause_and_abort_return_to_attract_mode() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
        game.step();
        if game.ticks != 0 {
            break;
        }
    }
    assert_eq!(game.ticks, 1);
    let screen = game.state.screen;
    game.keys = vec![0x54]; // Hold
    for _ in 0..4 {
        game.step();
        assert_eq!(game.ticks, 1);
        assert!(game.state.screen == screen);
    }
    game.keys.push(0x70); // Escape
    for _ in 0..100 {
        game.step();
        if game.phase == MenuDelay {
            break;
        }
    }
    assert_eq!(game.phase, MenuDelay);
    assert_eq!(game.ticks, 1);
}

#[test]
fn desktop_wasd_remapping() {
    let mut g = Game::desktop();
    for _ in 0..20 {
        g.step();
        if g.phase == MenuDelay {
            break;
        }
    }
    g.keys = vec![0x46];
    for _ in 0..20 {
        g.step();
        if g.phase == Redefine || g.state[0x28] == 0x54 {
            break;
        }
    }
    g.keys.clear();
    for _ in 0..32 {
        g.step();
    }
    // Up, Down, duplicate Down, reserved Hold, Left, Right, Jump.
    for (code, count) in [
        (0x21, 1),
        (0x51, 2),
        (0x51, 2),
        (0x54, 2),
        (0x41, 3),
        (0x32, 4),
        (0x62, 5),
    ] {
        g.keys = vec![code];
        g.step();
        g.keys.clear();
        g.step();
        assert_eq!(g.state[0x60], count, "after key {code:x}");
        if count < 5 {
            assert!(g.take_completed_keys().is_none());
        }
    }
    let bindings = g.take_completed_keys().unwrap();
    assert_eq!(bindings, [0x32, 0x41, 0x51, 0x21, 0x62]);
    assert!(g.take_completed_keys().is_none());
    let mut g = Game::desktop();
    g.restore_keys_on_boot(bindings);
    g.step();
    // MOS INKEY stores complemented key numbers.
    assert_eq!(&g.state[0x61..0x66], &[!0x32, !0x41, !0x51, !0x21, !0x62]);
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks > 0 {
            break;
        }
    }
    assert_eq!(g.ticks, 1);
    g.keys = vec![0x51];
    g.step();
    assert_eq!(g.state[0x60], 4, "S must set Down during gameplay");
}

#[test]
fn redefine_keys() {
    for held in [false, true] {
        let mut g = Game::boot();
        for _ in 0..20 {
            g.step();
            if g.phase == MenuDelay {
                break;
            }
        }
        g.keys = vec![0x46];
        for _ in 0..20 {
            g.step();
            if g.phase == Redefine || g.state[0x28] == 0x54 {
                break;
            }
        }
        if !held {
            g.keys.clear();
        }
        for _ in 0..32 {
            g.step();
        }
        g.keys.clear();
        let (capture, keys): (&[u8], &[u8]) = if held {
            (
                include_bytes!("../tests/fixtures/held-keys.bin"),
                &[0x21, 0x51, 0x41, 0x32, 0x62, 0x49],
            )
        } else {
            (
                include_bytes!("../tests/fixtures/tap-keys.bin"),
                &[0x10, 0x41, 0x36, 0x37, 0x62],
            )
        };
        assert_eq!(&g.state[0x60..0x66], &capture[..6]);
        for (index, &code) in keys.iter().enumerate() {
            g.keys = vec![code];
            g.step();
            g.keys.clear();
            g.step();
            assert_eq!(
                &g.state[0x60..0x66],
                &capture[(index + 1) * 6..(index + 2) * 6],
                "key {code:x} after held={held}"
            );
        }
    }
}

#[test]
fn natural_level_progression() {
    let input = std::fs::read("tests/fixtures/route.bin").unwrap();
    let trace = std::fs::read("tests/fixtures/route-reference.bin").unwrap();
    let mut diffs = trace.as_chunks::<3>().0.iter();
    let mut frame = vec![0u8; 21112];
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks > 0 {
            break;
        }
    }
    let mut compared = 0;
    let mut native_ms = 0u64;
    let mut timeline = Vec::new();
    let oracle: Vec<u64> = std::fs::read_to_string("tests/fixtures/route-cycles.csv")
        .unwrap()
        .lines()
        .map(|v| v.parse().unwrap())
        .collect();
    for i in 0..=input.len() {
        let Some(first) = diffs.next() else { break };
        for change in std::iter::once(first).chain(diffs.by_ref()) {
            let index = u16::from_le_bytes([change[0], change[1]]);
            if index == 65535 {
                break;
            }
            frame[index as usize] = change[2];
        }
        let actual = [
            &g.state[32..112],
            &g.state[1024..1064],
            &g.state[1536..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        if let Some(j) = actual.iter().zip(&frame).position(|(a, b)| a != b) {
            panic!(
                "tick {i}, level {} byte {j} expected {} got {}",
                g.state[80], frame[j], actual[j]
            );
        }
        timeline.push((
            native_ms,
            oracle[i],
            g.state[80],
            g.state[32],
            g.sounds.len(),
        ));
        compared += 1;
        if i == input.len() {
            break;
        }
        g.keys.clear();
        for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if input[i] & (1 << j) != 0 {
                g.keys.push(k);
            }
        }
        for _ in 0..500 {
            g.step();
            native_ms += u64::from(g.step_ms);
            if g.ticks == i + 2 {
                break;
            }
        }
        assert_eq!(g.ticks, i + 2);
    }
    println!(
        "Compared {compared} frames, reached level {}",
        g.state[80] + 1
    );
    assert_eq!(compared, input.len() + 1);
    assert_eq!(compared, oracle.len());
    let max_us = timeline
        .iter()
        .map(|&(ms, cycles, ..)| (ms * 2000).abs_diff(cycles) / 2)
        .max()
        .unwrap();
    println!("Full route maximum drift {max_us} microseconds");
    assert!(max_us < 20000, "drift exceeded one 50 Hz refresh");
    if std::env::var_os("RUSTYEGG_REPORT").is_some() {
        let data = timeline
            .iter()
            .map(|(ms, cycles, level, lives, sounds)| {
                format!("{ms},{cycles},{level},{lives},{sounds}\n")
            })
            .collect::<String>();
        std::fs::write("route-timing.csv", data).unwrap();
    }
    let expected = std::fs::read("tests/fixtures/route-sounds.bin").unwrap();
    let notes = g
        .sounds
        .iter()
        .flat_map(|event| event.note.command())
        .collect::<Vec<_>>();
    assert_eq!(notes.len(), expected.len());
    for (j, (n, e)) in notes.iter().zip(expected).enumerate() {
        assert_eq!(*n, e, "sound byte {j}");
    }
    assert_eq!(g.state[80], 8);
    assert_eq!(g.state[32], 9);
    assert_eq!(notes.len(), 6107 * 8);
}

#[test]
fn shortcuts_block_scores_until_the_next_game() {
    for key in [0x76, 0x77] {
        let mut game = Game::desktop();
        for assisted in [true, false] {
            for i in 0..500 {
                game.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
                game.step();
                if game.phase == Input {
                    break;
                }
            }
            assert_eq!(game.phase, Input);
            let rankings = game.state.rankings;
            if assisted {
                game.keys = vec![0, key];
                game.step();
                game.keys.clear();
                for _ in 0..100 {
                    if game.phase == Input {
                        break;
                    }
                    game.step();
                }
            }
            assert_eq!(game.phase, Input);
            game.keys.clear();
            game.state.lives[0] = 1;
            game.state.score.digits[3] = 9;
            game.state.dead = 1;
            for _ in 0..500 {
                game.step();
                if game.entering_name() || game.phase == MenuDelay {
                    break;
                }
            }
            assert_eq!(game.entering_name(), !assisted, "key {key:#x}");
            if assisted {
                assert_eq!(game.phase, MenuDelay);
                assert_eq!(game.state.rankings, rankings);
                assert!(game.take_completed_scores().is_none());
            }
        }
    }
}

#[test]
fn add_one_life_per_press() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    assert_eq!(game.phase, Input);
    let mut expected = game.state.lives;
    let score = game.state.score;
    game.keys = vec![0x77];
    game.step();
    assert_eq!(game.state.lives, expected);
    for _ in 0..2 {
        game.keys = vec![0, 0x77];
        game.step();
        expected[0] += 1;
        assert_eq!(game.state.lives, expected);
        game.step();
        assert_eq!(game.state.lives, expected);
        assert_eq!(game.state.score, score);
        game.keys = vec![0];
        game.step();
    }
}

#[test]
fn skip_level_once_per_press() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    assert_eq!(game.phase, Input);
    let lives = game.state.lives;
    let score = game.state.score;
    game.keys = vec![0x76];
    game.step();
    assert_eq!(game.state.level, 0);
    for level in 1..=2 {
        game.keys = vec![0, 0x76];
        for _ in 0..100 {
            game.step();
            if game.phase == Input {
                break;
            }
        }
        assert_eq!(game.phase, Input);
        game.step();
        assert_eq!(game.state.level, level);
        assert_eq!(game.state.lives, lives);
        assert_eq!(game.state.score, score);
        game.keys = vec![0];
        game.step();
    }
}

#[test]
fn bonus_cadence() {
    let mut game = Game::boot();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    game.keys.clear();
    for level in 0..8 {
        game.state[0x39] = 0;
        game.step();
        assert_eq!(game.phase, StartBonus);
        let mut bonus = 0u64;

        for _ in 0..300 {
            game.step();
            bonus += u64::from(game.step_ms);
            if game.phase == NextLevel {
                break;
            }
        }

        let mut redraw = 0u64;
        for _ in 0..100 {
            game.step();
            redraw += u64::from(game.step_ms);
            if game.phase == Input {
                break;
            }
        }
        assert_eq!(game.state[0x50], level + 1);
        let time = |address: &str| -> u64 {
            include_str!("../tests/fixtures/bonus.csv")
                .lines()
                .find_map(|row| {
                    let mut cells = row.split(',');
                    if cells.next()?.parse::<u8>().ok()? == level + 1 && cells.next()? == address {
                        cells.next()?.parse().ok()
                    } else {
                        None
                    }
                })
                .unwrap()
        };
        let bonus_end = time("2a30");
        assert!(
            (bonus * 2000).abs_diff(bonus_end - time("2a0a")) <= 4000,
            "level {level} bonus duration"
        );
        assert!(
            (redraw * 2000).abs_diff(time("29dd") - bonus_end) <= 6000,
            "level {level} redraw duration"
        );
    }
}
#[test]
fn later_rounds_and_wrap() {
    let reference = std::fs::read("tests/fixtures/late.bin").unwrap();
    let mut g = Game::boot();
    g.late = Some((0, 0));
    let frames = reference.as_chunks::<21112>().0;
    for (i, expected) in frames.iter().enumerate() {
        for j in 0..500 {
            g.keys = if i == 0 {
                if j < 20 { vec![0x51] } else { vec![0x12] }
            } else {
                vec![]
            };
            g.step();
            if g.ticks > i {
                break;
            }
        }
        assert_eq!(g.ticks, i + 1);
        let actual = [
            &g.state[32..112],
            &g.state[1024..1064],
            &g.state[1536..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        if let Some(offset) = actual.iter().zip(expected).position(|(a, b)| a != b) {
            panic!(
                "tick {i} byte {offset} expected {} got {}",
                expected[offset], actual[offset]
            );
        }
    }
    assert_eq!(g.late.unwrap().0, 6);
    assert_eq!(g.state[0x50], 0);
}

#[test]
#[ignore = "times simulation only, excluding audio synthesis and presentation"]
fn compare_route_engines() {
    use std::time::{Duration, Instant};

    let mut reference = Game::boot();
    let mut native = Game::boot();
    let mut elapsed = [Duration::ZERO; 2];
    let mut steps = 0;
    let mut compare = |game: &mut Game| {
        reference.keys.clone_from(&game.keys);
        let start = Instant::now();
        reference.step_inner::<true>();
        elapsed[0] += start.elapsed();
        let start = Instant::now();
        game.step_inner::<false>();
        elapsed[1] += start.elapsed();
        steps += 1;
        assert!(*game == reference, "divergence at step {steps}");
    };
    for i in 0..500 {
        native.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
        compare(&mut native);
        if native.ticks != 0 {
            break;
        }
    }
    let route = std::fs::read("tests/fixtures/route.bin").unwrap();
    for (i, mask) in route.iter().enumerate() {
        native.keys.clear();
        for (j, key) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if mask & (1 << j) != 0 {
                native.keys.push(key);
            }
        }
        for _ in 0..500 {
            compare(&mut native);
            if native.ticks == i + 2 {
                break;
            }
        }
        assert_eq!(native.ticks, i + 2);
    }
    println!(
        "{steps} matching steps, {} ticks, interpreter {:?}, native {:?}",
        native.ticks, elapsed[0], elapsed[1]
    );
}
