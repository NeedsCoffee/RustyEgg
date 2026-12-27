use bytemuck::Zeroable;

#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum FixedKey {
    Shift = 0,
    F8 = 0x76,
    F9 = 0x77,
    One = 0x30,
    Two = 0x31,
    Three = 0x11,
    Four = 0x12,
    Start = 0x51,
    Redefine = 0x46,
    Pause = 0x54,
    Escape = 0x70,
}

#[repr(transparent)]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, derive(bytemuck::Pod))]
pub(super) struct Bindings([u8; 5]);

impl Bindings {
    pub(super) const DEFAULT_KEYS: [u8; 5] = [0x67, 0x66, 0x61, 0x41, 0x62];

    // Only the interpreter comparison needs complemented BBC key codes.
    fn storage_code(code: u8) -> u8 {
        if cfg!(test) { !code } else { code }
    }

    pub(super) fn keys(self) -> [u8; 5] {
        self.0.map(Self::storage_code)
    }

    pub(super) fn key(self, slot: usize) -> u8 {
        Self::storage_code(self.0[slot])
    }

    pub(super) fn assign(&mut self, slot: usize, code: u8) {
        self.0[slot] = Self::storage_code(code);
    }
}

impl From<[u8; 5]> for Bindings {
    fn from(keys: [u8; 5]) -> Self {
        Self(keys.map(Self::storage_code))
    }
}

pub(super) struct MatrixKey {
    pub(super) row: u8,
    pub(super) column: u8,
}

impl From<u8> for MatrixKey {
    fn from(code: u8) -> Self {
        Self {
            row: code >> 4,
            column: code & 0x0f,
        }
    }
}

#[repr(transparent)]
#[derive(Default, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Controls(pub(super) u8);

impl Controls {
    const RIGHT: u8 = 1;
    const LEFT: u8 = 2;
    const DOWN: u8 = 4;
    const UP: u8 = 8;
    const JUMP: u8 = 16;
    pub(super) const QUIT: Self = Self(128);

    pub(super) fn press(&mut self, index: usize) {
        self.0 |= 1 << index;
    }
    pub(super) fn idle(self) -> bool {
        self.0 == 0
    }
    pub(super) fn quit(self) -> bool {
        self.0 & Self::QUIT.0 != 0
    }
    pub(super) fn jump(self) -> bool {
        self.0 & Self::JUMP != 0
    }
    pub(super) fn directions(self) -> u8 {
        self.0 & (Self::RIGHT | Self::LEFT | Self::DOWN | Self::UP)
    }
    pub(super) fn movement(self) -> (i8, i8) {
        let pressed = |key| i8::from(self.0 & key != 0);
        (
            pressed(Self::RIGHT) - pressed(Self::LEFT),
            2 * (pressed(Self::UP) - pressed(Self::DOWN)),
        )
    }
}
