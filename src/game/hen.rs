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
    pub(super) fn from_bit(bit: u8) -> Option<Self> {
        match bit {
            1 => Some(Self::Left),
            2 => Some(Self::Right),
            4 => Some(Self::Up),
            8 => Some(Self::Down),
            _ => None,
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
    pub(super) pose: HenPose,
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

    pub(super) fn sprite(self) -> u8 {
        const FIRST_HEN: u8 = 21;
        FIRST_HEN + self as u8
    }

    pub(super) fn extends_left(self) -> bool {
        matches!(self, Self::HeadDownLeft | Self::PeckLeft)
    }
}

impl Hen {
    pub(super) fn step(&mut self) {
        use HenPose::*;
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

    pub(super) fn peck(&mut self) {
        use HenPose::*;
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
