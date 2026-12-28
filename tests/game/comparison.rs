//! Differential execution and the original register and stack view.
use super::*;

impl Game {
    /// Check a native return against both continuation representations.
    pub(super) fn transition(&mut self, next: Phase, cycles: u64) -> Phase {
        self.cycles += cycles;
        let expected = self.continuations.pop().unwrap();
        assert_eq!(self.resume(), expected.address());
        if expected == TestReturn {
            assert_eq!(next, PlayFootstep);
            return expected;
        }
        assert_eq!(next, expected);
        next
    }
    /// Consume a completed service using the selected engine’s stack.
    pub(super) fn after_request(&mut self) -> Phase {
        self.request = Request::None;
        if self.comparing_reference {
            return Phase::from_address(self.resume());
        }
        let next = self
            .pending
            .host
            .take()
            .expect("missing host response phase");
        self.transition(next, 0)
    }
    /// Unwind the saved attract-mode continuation.
    pub(super) fn exit_attract_mode(&mut self) {
        self.pending.menu = None;
        debug_assert_eq!(self.continuations.first(), Some(&Phase::ChoosePlayers));
        self.continuations.truncate(1);
        self.x = self.nz(self.state.menu_depth);
        self.sp = self.x;
    }

    /// Set zero and negative flags from one byte.
    pub(super) const fn nz(&mut self, v: u8) -> u8 {
        self.n = v >= 128;
        self.z = v == 0;
        v
    }
    /// Write one byte into reference memory.
    pub(super) fn store(&mut self, address: usize, value: u8) {
        self.state[address] = value;
    }
    /// Set comparison flags without storing the subtraction.
    pub(super) fn compare(&mut self, a: u8, b: u8) {
        self.c = a >= b;
        self.nz(a.wrapping_sub(b));
    }
    /// Add a byte with carry and update flags.
    pub(super) fn add(&mut self, v: u8) {
        let sum = self.a as u16 + v as u16 + self.c as u16;
        self.c = sum > 255;
        self.a = self.nz(sum as u8);
    }
    /// Shift or rotate one byte through carry.
    pub(super) fn shift(&mut self, v: u8, right: bool, rotate: bool) -> u8 {
        let carry = rotate && self.c;
        self.c = if right { v & 1 != 0 } else { v >= 128 };
        self.nz(if right { v >> 1 } else { v << 1 | carry as u8 })
    }
    /// Read a reference pointer at the supplied offset.
    pub(super) fn ptr(&self, i: usize) -> usize {
        self.state[i] as usize + 256 * self.state[i + 1] as usize
    }
    /// Record the native destination and corresponding BBC return.
    pub(super) fn trace_call(&mut self, next: Phase) {
        self.continuations.push(next);
        self.call(next.address() - 1);
    }

    // Decode the independent interpreter's stack for full-state comparison.
    /// Reconstruct pending phase state for replay.
    pub(super) fn restore_continuations(&mut self) {
        self.continuations.clear();
        self.pending = phase::Pending::default();
        for pair in self.state[257 + usize::from(self.sp)..512].rchunks_exact(2) {
            let next = Phase::from_address(u16::from_le_bytes([pair[0], pair[1]]) + 1);
            self.pending.restore_destination(next);
            self.continuations.push(next);
        }
    }

    /// Write one byte to the descending reference stack.
    pub(super) fn push(&mut self, b: u8) {
        self.state[256 + self.sp as usize] = b;
        self.sp = self.sp.wrapping_sub(1);
    }
    /// Read one byte from the reference stack.
    pub(super) fn pop(&mut self) -> u8 {
        self.sp = self.sp.wrapping_add(1);
        self.state[256 + self.sp as usize]
    }
    // Preserve the stack bytes visible in the BBC RAM snapshot. Synchronous
    // calls return through Rust and never consult the saved address.
    /// Trace a nested native call and restore the caller’s site.
    pub(super) fn invoke<T>(&mut self, address: u16, routine: impl FnOnce(&mut Self) -> T) -> T {
        self.call(address);
        let output = routine(self);
        self.sp = self.sp.wrapping_add(2);
        output
    }
    /// Push a BBC subroutine return address.
    #[inline(never)]
    pub(super) fn call(&mut self, v: u16) {
        self.push((v >> 8) as u8);
        self.push(v as u8);
    }
    /// Pop the saved address and advance past the call.
    pub(super) fn resume(&mut self) -> u16 {
        let lo = self.pop();
        u16::from_le_bytes([lo, self.pop()]) + 1
    }
    /// Mirror one display service in the reference state.
    pub(super) fn display_byte(&mut self) {
        self.output_byte(self.a);
    }

    /// Run both engines from cloned state and fail at the first observable divergence.
    pub(super) fn compare_step(&mut self) {
        let mut reference = self.clone();
        self.step_inner::<false>();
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
                (self.keyboard.pressed, self.keyboard.selected),
                (reference.keyboard.pressed, reference.keyboard.selected),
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
                    g.name_row,
                    g.death_notes,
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
            assert_eq!(self.pacing.tone_queue, reference.pacing.tone_queue);
            assert_eq!(self.vdu.cursor, reference.vdu.cursor);
            assert_eq!(self.vdu, reference.vdu);
            assert!(
                *self == reference,
                "remaining game state at tick {}",
                self.ticks
            );
        }
    }
    // Translate the independent interpreter state only at the host boundary.
    /// Translate a reference service entry into the shared host operation.
    pub(super) fn interpreter_request(&self) -> Request {
        let addr = usize::from(u16::from_le_bytes([self.x, self.y]));
        match (self.phase, self.a) {
            (Delay, units) => Request::DelayFor(units),
            (KeyboardRequest, 129) => Request::Key(!self.x),
            (KeyboardRequest, 121) => Request::Modifier(self.x & 127),
            (KeyboardRequest, 122) => Request::FirstKey,
            (SystemRequest, 3) => Request::Clock,
            (SystemRequest, 7) => Request::Sound(Note::from_command(&self.state[addr..addr + 8])),
            (SystemRequest, 0) => Request::Name,
            (KeyboardRequest, _) => Request::KeyboardBarrier,
            (SystemRequest, _) => Request::SystemBarrier,
            _ => Request::None,
        }
    }

    /// Run one scheduler step in the selected comparison mode.
    pub(super) fn step_inner<const REFERENCE: bool>(&mut self) {
        self.comparing_reference = REFERENCE;
        self.advance_frame();
        self.comparing_reference = false;
        if REFERENCE {
            self.restore_scheduler();
        }
    }

    // Reconstruct only the values live across a yield. At a partial menu
    // delay the high byte decrements when the low byte reaches zero.
    /// Recover host bookkeeping from interpreter-visible registers and memory.
    pub(super) fn restore_scheduler(&mut self) {
        self.restore_continuations();
        let waiting_for = |phase| self.phase == phase || self.continuations.contains(&phase);
        self.name_row = if [FlushKeys, DisableEscape, ReadName, CopyName]
            .into_iter()
            .any(waiting_for)
        {
            Some(usize::from(self.state.index - 1))
        } else {
            None
        };
        self.death_notes = if waiting_for(NextNote) {
            // The reference counter includes the note already sent to the host.
            let remaining = usize::from(self.state.counter) - 1;
            &assets::DEATH_NOTES[assets::DEATH_NOTES.len() - remaining..]
        } else {
            &[]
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
        self.keyboard.pressed = false;
        self.keyboard.selected = None;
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
            self.keyboard.pressed = self.x != 0;
        } else if matches!(self.phase, ValidateBinding | CheckKeyboard) {
            self.keyboard.selected = (self.x != u8::MAX).then_some(self.x);
        }
    }

    /// Capture phase-specific comparison state before dispatch.
    pub(super) fn before_phase(&mut self, p: Phase) {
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
        if self.transitions {
            if p == CheckDeath && self.ticks == 1 {
                self.state[0x4f] = 1;
            }
            if p == CheckLevel && self.ticks >= 2 {
                self.state[0x39] = 0;
                self.state[0x3d] = 1;
            }
        }
        if let Some((section, age)) = self.late.as_mut() {
            match p {
                StartLevel => {
                    if let Some(&level) = [8, 16, 24, 32, 255].get(*section) {
                        self.state[0x50] = level;
                    }
                    *section += 1;
                    *age = 0;
                }
                MovePlayer | Move if (p == MovePlayer) == self.comparing_reference => {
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
    }
}
