//! Per-player progress survives a change of turn. Animation is derived separately from motion.

use super::assets::SpriteId;
use super::{Score, board::Pickup, state::Facing};
use bytemuck::Zeroable;
/// Saved turn plus independent egg and grain flags for one player.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct PlayerRecord {
    #[cfg(not(test))]
    pub(super) lives: u8,
    #[cfg(not(test))]
    pub(super) level: u8,
    pub(super) turn: Turn,
    #[cfg(test)]
    reserved: [u8; 4],
    #[cfg(test)]
    pickups: [[u8; 16]; 2],
    #[cfg(not(test))]
    pickups: [[bool; 16]; 2],
    #[cfg(test)]
    spare: [u8; 16],
}

/// Score and bonus state copied into active working storage.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct Turn {
    pub(super) score: Score,
    pub(super) bonus: [u8; 3],
    #[cfg(not(test))]
    pub(super) bonus_done: bool,
    #[cfg(test)]
    pub(super) bonus_done: u8,
}

impl PlayerRecord {
    /// Make all objects available at the start of a level.
    pub(super) fn reset_pickups(&mut self) {
        self.pickups = Default::default();
    }

    /// Read an object flag by its layout index within the pickup kind.
    pub(super) fn collected(&self, kind: Pickup, index: u8) -> bool {
        let flag = self.pickups[kind as usize][usize::from(index)];
        #[cfg(test)]
        {
            flag != 0
        }
        #[cfg(not(test))]
        {
            flag
        }
    }

    /// Remember a removed object so rebuilding this level omits it.
    pub(super) fn collect(&mut self, kind: Pickup, index: u8) {
        let flag = &mut self.pickups[kind as usize][usize::from(index)];
        #[cfg(test)]
        {
            *flag = flag.wrapping_sub(1);
        }
        #[cfg(not(test))]
        {
            *flag = true;
        }
    }
}

/// Animation frames grouped by facing and stride.
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum PlayerPose {
    Right,
    RightStep,
    RightStride,
    Left,
    LeftStep,
    LeftStride,
    Front,
    ClimbStep,
    ClimbStride,
}

impl PlayerPose {
    /// Choose stride from the offset within a tile, using rest when stationary.
    pub(super) const fn at(facing: Facing, offset: u8, moving: bool) -> Self {
        use PlayerPose::{
            ClimbStep, ClimbStride, Front, Left, LeftStep, LeftStride, Right, RightStep,
            RightStride,
        };
        let (rest, step, stride) = match facing {
            Facing::Right => (Right, RightStep, RightStride),
            Facing::Left => (Left, LeftStep, LeftStride),
            Facing::Front => (Front, ClimbStep, ClimbStride),
        };
        match (moving, offset) {
            (true, 2..=3) => step,
            (true, 6..=7) => stride,
            _ => rest,
        }
    }

    /// Map the pose to its one-based image code.
    pub(super) const fn sprite(self) -> SpriteId {
        match self {
            Self::Right => SpriteId::from_code(6),
            Self::RightStep => SpriteId::from_code(7),
            Self::RightStride => SpriteId::from_code(8),
            Self::Left => SpriteId::from_code(9),
            Self::LeftStep => SpriteId::from_code(10),
            Self::LeftStride => SpriteId::from_code(11),
            Self::Front => SpriteId::from_code(12),
            Self::ClimbStep => SpriteId::from_code(13),
            Self::ClimbStride => SpriteId::from_code(14),
        }
    }
}
