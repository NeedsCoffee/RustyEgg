use super::assets::SpriteId;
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
    pub(super) const fn from_bit(bit: u8) -> Option<Self> {
        match bit {
            1 => Some(Self::Left),
            2 => Some(Self::Right),
            4 => Some(Self::Up),
            8 => Some(Self::Down),
            _ => None,
        }
    }

    pub(super) const fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub(super) const fn opposite(self) -> Self {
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
    pub(super) pose: HenPose,
    pub(super) direction: Direction,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum HenPhase {
    #[default]
    Choose = 0,
    HalfStep,
    LowerHead,
    Eat,
    Peck,
    RaiseHead,
}
impl HenPhase {
    #[cfg(test)]
    pub(super) const fn byte(self) -> u8 {
        [0, 1, 2, 4, 8, 16][self as usize]
    }

    pub(super) const fn next(self) -> Self {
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

#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum HenPose {
    #[default]
    Right,
    StepRight,
    Left,
    StepLeft,
    Climb,
    ClimbStep,
    HeadDownRight,
    PeckRight,
    HeadDownLeft,
    PeckLeft,
}

impl HenPose {
    #[cfg(test)]
    pub(super) const ALL: [Self; 10] = [
        Self::Right,
        Self::StepRight,
        Self::Left,
        Self::StepLeft,
        Self::Climb,
        Self::ClimbStep,
        Self::HeadDownRight,
        Self::PeckRight,
        Self::HeadDownLeft,
        Self::PeckLeft,
    ];

    pub(super) const fn sprite(self) -> SpriteId {
        match self {
            Self::Right => SpriteId::from_code(21),
            Self::StepRight => SpriteId::from_code(22),
            Self::Left => SpriteId::from_code(23),
            Self::StepLeft => SpriteId::from_code(24),
            Self::Climb => SpriteId::from_code(25),
            Self::ClimbStep => SpriteId::from_code(26),
            Self::HeadDownRight => SpriteId::from_code(27),
            Self::PeckRight => SpriteId::from_code(28),
            Self::HeadDownLeft => SpriteId::from_code(29),
            Self::PeckLeft => SpriteId::from_code(30),
        }
    }

    pub(super) const fn extends_left(self) -> bool {
        matches!(self, Self::HeadDownLeft | Self::PeckLeft)
    }
}

impl Hen {
    pub(super) fn step(&mut self) {
        use HenPose::{Climb, ClimbStep, Left, Right, StepLeft, StepRight};
        let (pixel, tile, step, standing, walking) = match self.direction {
            Direction::Left => (&mut self.x, &mut self.col, -1, Left, StepLeft),
            Direction::Right => (&mut self.x, &mut self.col, 1, Right, StepRight),
            Direction::Up => (&mut self.y, &mut self.row, 1, Climb, ClimbStep),
            Direction::Down | Direction::Idle => (&mut self.y, &mut self.row, -1, Climb, ClimbStep),
        };
        *pixel = pixel.wrapping_add_signed(step * 4);
        if self.phase == HenPhase::HalfStep {
            *tile = tile.wrapping_add_signed(step);
            self.pose = standing;
        } else {
            self.pose = walking;
        }
        self.phase = self.phase.next();
    }

    pub(super) const fn peck(&mut self) {
        use HenPose::{HeadDownLeft, HeadDownRight, Left, PeckLeft, PeckRight, Right};
        self.phase = self.phase.next();
        self.pose = match (self.direction, self.phase) {
            (Direction::Left, HenPhase::Choose) => Left,
            (_, HenPhase::Choose) => Right,
            (Direction::Left, HenPhase::Peck) => PeckLeft,
            (_, HenPhase::Peck) => PeckRight,
            (Direction::Left, _) => HeadDownLeft,
            _ => HeadDownRight,
        };
    }
}
