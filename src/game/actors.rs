//! Actor data and the eight-slot update schedule. Native actor routines apply terrain and timing rules.

use super::assets::SpriteId;
use bytemuck::Zeroable;

/// Duck orientation and alternating wing frame.
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum DuckPose {
    #[default]
    Right,
    RightFlap,
    Left,
    LeftFlap,
}

impl DuckPose {
    /// Read orientation independently of wing phase.
    pub(super) const fn faces_right(self) -> bool {
        matches!(self, Self::Right | Self::RightFlap)
    }

    /// Alternate wings while adopting the requested direction.
    pub(super) const fn flap(self, right: bool) -> Self {
        match (right, self) {
            (true, Self::Right | Self::Left) => Self::RightFlap,
            (false, Self::Right | Self::Left) => Self::LeftFlap,
            (true, _) => Self::Right,
            (false, _) => Self::Left,
        }
    }

    /// Select the matching duck image.
    pub(super) const fn sprite(self) -> SpriteId {
        match self {
            Self::Right => SpriteId::from_code(15),
            Self::RightFlap => SpriteId::from_code(16),
            Self::Left => SpriteId::from_code(17),
            Self::LeftFlap => SpriteId::from_code(18),
        }
    }
}

/// Byte coordinates and signed velocity for the caged or pursuing bird.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
pub(super) struct Duck {
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) dx: i8,
    pub(super) dy: i8,
    #[cfg(test)]
    pub(super) pose: u8,
    #[cfg(not(test))]
    pose: DuckPose,
    #[cfg(test)]
    pub(super) free: u8,
    #[cfg(not(test))]
    free: bool,
}

impl Duck {
    /// Reset movement while preserving this difficulty’s release flag.
    pub(super) fn spawn(&mut self) {
        *self = Self {
            x: 4,
            y: 204,
            free: self.free,
            ..Self::default()
        };
    }

    /// Set whether pursuit and contact are active.
    pub(super) const fn set_released(&mut self, released: bool) {
        #[cfg(test)]
        {
            self.free = released as u8;
        }
        #[cfg(not(test))]
        {
            self.free = released;
        }
    }

    /// Read the release flag in either state representation.
    pub(super) const fn released(self) -> bool {
        #[cfg(test)]
        {
            self.free != 0
        }
        #[cfg(not(test))]
        {
            self.free
        }
    }

    /// Decode the current wing frame.
    pub(super) const fn pose(self) -> DuckPose {
        #[cfg(test)]
        {
            use DuckPose::*;
            [Right, RightFlap, Left, LeftFlap][self.pose as usize]
        }
        #[cfg(not(test))]
        {
            self.pose
        }
    }

    /// Apply signed velocity with byte wrap and alternate wings.
    pub(super) const fn advance(&mut self, right: bool) {
        self.x = self.x.wrapping_add_signed(self.dx);
        self.y = self.y.wrapping_add_signed(self.dy);
        let pose = self.pose().flap(right);
        #[cfg(test)]
        {
            self.pose = pose as u8;
        }
        #[cfg(not(test))]
        {
            self.pose = pose;
        }
    }
}

/// Two platforms sharing one horizontal coordinate and alternating turns.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, PartialEq, Eq, Zeroable)]
pub(super) struct Lift {
    pub(super) x: u8,
    pub(super) y: [u8; 2],
    #[cfg(test)]
    pub(super) second: u8,
    #[cfg(not(test))]
    second: bool,
}

impl Lift {
    /// Restore both initial heights and select the first platform.
    pub(super) fn reset(&mut self) {
        self.y = [8, 90];
        self.second = Default::default();
    }

    /// Index of the platform due to move.
    pub(super) fn moving_slot(self) -> usize {
        #[cfg(test)]
        {
            usize::from(self.second != 0)
        }
        #[cfg(not(test))]
        {
            usize::from(self.second)
        }
    }

    /// Return the proposed height and whether it wrapped from 224 to six.
    pub(super) fn next_height(self) -> (u8, bool) {
        let height = self.y[self.moving_slot()].wrapping_add(2);
        let reset = height == 224;
        (if reset { 6 } else { height }, reset)
    }

    /// Commit a height and hand the next turn to the other platform.
    pub(super) fn advance(&mut self, height: u8) {
        self.y[self.moving_slot()] = height;
        self.second = !self.second;
    }
}

// Direction bits are also used to sample a legal move from the random byte.
/// Single-bit path choices with zero reserved for idle.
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
    /// Decode a direction bit for the movement decision.
    pub(super) const fn from_bit(bit: u8) -> Option<Self> {
        match bit {
            1 => Some(Self::Left),
            2 => Some(Self::Right),
            4 => Some(Self::Up),
            8 => Some(Self::Down),
            _ => None,
        }
    }

    /// Whether the chosen route runs along a platform.
    pub(super) const fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    /// Return the reverse route for filtering at junctions.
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

/// Hen position in pixels and cells plus its current animation.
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

/// State of a two-part step or a grain-pecking sequence.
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
    /// Encode the phase for comparison memory.
    #[cfg(test)]
    pub(super) const fn byte(self) -> u8 {
        [0, 1, 2, 4, 8, 16][self as usize]
    }

    /// Advance the movement or feeding sequence.
    pub(super) const fn next(self) -> Self {
        match self {
            Self::Choose => Self::HalfStep,
            Self::HalfStep | Self::RaiseHead => Self::Choose,
            Self::LowerHead => Self::Eat,
            Self::Eat => Self::Peck,
            Self::Peck => Self::RaiseHead,
        }
    }

    /// Decode the reference phase byte.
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

/// Walking and feeding frames indexed by direction.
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

    /// Select the matching hen image.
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

    /// Whether the sprite origin must shift left for pecking.
    pub(super) const fn extends_left(self) -> bool {
        matches!(self, Self::HeadDownLeft | Self::PeckLeft)
    }
}

impl Hen {
    /// Advance movement and animation together.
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

    /// Animate feeding without walking into the grain cell.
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

/// Eight-slot clock with a separate descending hen cursor.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Default, Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct Schedule {
    hen: u8,
    last: u8,
    tick: u8,
}

/// Work assigned to the current slot, including potentially absent hens.
#[derive(Clone, Copy)]
pub(super) enum Update {
    Hen { index: u8, restarted: bool },
    Clock,
    Duck,
}

impl Schedule {
    /// Expose the slot to the comparison harness.
    #[cfg(test)]
    pub(super) fn tick(self) -> u8 {
        self.tick
    }

    /// Use the shorter hen rotation from difficulty four.
    pub(super) fn new(difficulty: u8) -> Self {
        // Empty slots still consume a turn on levels with fewer hens.
        Self {
            last: if difficulty < 4 { 8 } else { 5 },
            ..Self::default()
        }
    }

    /// Advance before dispatch, reserving slot zero for duck and four for time.
    pub(super) const fn advance(&mut self) -> Update {
        self.tick = (self.tick + 1) % 8;
        match self.tick {
            0 => Update::Duck,
            4 => Update::Clock,
            _ => {
                let restarted = self.hen == 0;
                self.hen = if restarted { self.last } else { self.hen - 1 };
                Update::Hen {
                    index: self.hen,
                    restarted,
                }
            }
        }
    }

    /// Permit movement sounds on even slots.
    pub(super) const fn footstep_due(self) -> bool {
        self.tick.is_multiple_of(2)
    }
}
