use bytemuck::Zeroable;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Modifier {
    Shift,
    Control,
}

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

#[derive(Clone, Copy)]
pub enum Control {
    Right,
    Left,
    Down,
    Up,
    Jump,
}

impl Control {
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Left => "Left",
            Self::Down => "Down",
            Self::Up => "Up",
            Self::Jump => "Jump",
        }
    }

    pub const POLL: [Self; 5] = [Self::Right, Self::Left, Self::Down, Self::Up, Self::Jump];
}

impl Bindings {
    pub(super) const DEFAULT_KEYS: [u8; 5] = [0x67, 0x66, 0x61, 0x41, 0x62];

    // Only the interpreter comparison needs complemented BBC key codes.
    const fn storage_code(code: u8) -> u8 {
        if cfg!(test) { !code } else { code }
    }

    pub(super) fn keys(self) -> [u8; 5] {
        self.0.map(Self::storage_code)
    }

    pub(super) const fn key(self, slot: Control) -> u8 {
        Self::storage_code(self.0[slot as usize])
    }

    pub(super) const fn assign(&mut self, slot: Control, code: u8) {
        self.0[slot as usize] = Self::storage_code(code);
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

#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
#[derive(Default, Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct Controls(u8);

impl Controls {
    #[cfg(test)]
    pub(super) fn raw(self) -> u8 {
        self.0
    }
    #[cfg(test)]
    pub(super) fn advance_prompt(&mut self) {
        self.0 += 1;
    }

    const RIGHT: u8 = 1;
    const LEFT: u8 = 2;
    const DOWN: u8 = 4;
    const UP: u8 = 8;
    const JUMP: u8 = 16;
    pub(super) const QUIT: Self = Self(128);

    pub(super) const fn press(&mut self, slot: Control) {
        self.0 |= 1 << slot as usize;
    }
    pub(super) const fn idle(self) -> bool {
        self.0 == 0
    }
    pub(super) const fn quit(self) -> bool {
        self.0 & Self::QUIT.0 != 0
    }
    pub(super) const fn jump(self) -> bool {
        self.0 & Self::JUMP != 0
    }
    pub(super) const fn direction_count(self) -> u32 {
        (self.0 & (Self::RIGHT | Self::LEFT | Self::DOWN | Self::UP)).count_ones()
    }
    pub(super) fn movement(self) -> (i8, i8) {
        let pressed = |key| i8::from(self.0 & key != 0);
        (
            pressed(Self::RIGHT) - pressed(Self::LEFT),
            2 * (pressed(Self::UP) - pressed(Self::DOWN)),
        )
    }
}

pub(super) enum KeyLabel {
    Modifier(Modifier),
    Printable,
    Special(usize, super::assets::Caption),
    Function(u8),
    Unknown,
}

impl KeyLabel {
    pub(super) fn decode(code: u8, key: u8) -> Self {
        use super::assets::Caption;
        match code {
            0 => return Self::Modifier(Modifier::Shift),
            1 => return Self::Modifier(Modifier::Control),
            _ => {}
        }
        if key.is_ascii_graphic() {
            return Self::Printable;
        }
        let labels = [
            (0, Caption::Tab),
            (1, Caption::CapsLock),
            (2, Caption::ShiftLock),
            (27, Caption::Escape),
            (32, Caption::Space),
            (127, Caption::Delete),
            (13, Caption::Return),
            (139, Caption::Copy),
            (140, Caption::LeftArrow),
            (141, Caption::RightArrow),
            (142, Caption::DownArrow),
            (143, Caption::UpArrow),
        ];

        if let Some((i, (_, caption))) = labels
            .into_iter()
            .enumerate()
            .find(|(_, (value, _))| *value == key)
        {
            return Self::Special(i, caption);
        }
        match key {
            128..138 => Self::Function(key - 128),
            _ => Self::Unknown,
        }
    }
}
