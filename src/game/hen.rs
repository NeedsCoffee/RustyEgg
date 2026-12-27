use bytemuck::Zeroable;
// Direction bits are also used to sample a legal move from the random byte.
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum Direction {
    #[default]
    Idle = 0,
    Left = 1,
    Right = 2,
    Up = 4,
    Down = 8,
}

impl Direction {
    pub(super) fn from_bit(bit: u8) -> Self {
        match bit {
            0 => Self::Idle,
            1 => Self::Left,
            2 => Self::Right,
            4 => Self::Up,
            8 => Self::Down,
            _ => unreachable!("expected one direction bit"),
        }
    }

    pub(super) fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Idle => Self::Idle,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
pub(super) struct Hen {
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) col: u8,
    pub(super) row: u8,
    pub(super) phase: HenPhase,
    pub(super) pose: u8,
    pub(super) direction: Direction,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum HenPhase {
    #[default]
    Choose = 0,
    HalfStep = 1,
    LowerHead = 2,
    Eat = 4,
    Peck = 8,
    RaiseHead = 16,
}
impl HenPhase {
    pub(super) fn next(self) -> Self {
        match self {
            Self::Choose => Self::HalfStep,
            Self::HalfStep | Self::RaiseHead => Self::Choose,
            Self::LowerHead => Self::Eat,
            Self::Eat => Self::Peck,
            Self::Peck => Self::RaiseHead,
        }
    }

    #[cfg(test)]
    pub(super) fn from_byte(value: u8) -> Self {
        match value {
            0 => Self::Choose,
            1 => Self::HalfStep,
            2 => Self::LowerHead,
            4 => Self::Eat,
            8 => Self::Peck,
            16 => Self::RaiseHead,
            _ => panic!("unknown hen phase {value}"),
        }
    }
}
