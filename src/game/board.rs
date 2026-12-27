use super::state::SpriteColour;
use bytemuck::Zeroable;

#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct Board(
    #[cfg(not(test))] [Tile; Board::WIDTH as usize * Board::HEIGHT as usize],
    // The interpreter includes padding to the end of the second page.
    #[cfg(test)] [u8; 512],
);

impl Board {
    pub(super) const TILE_SIZE: u8 = 8;
    pub(super) const WIDTH: u8 = 20;
    pub(super) const HEIGHT: u8 = 25;

    pub(super) fn clear(&mut self) {
        *self = Self::zeroed();
    }

    pub(super) fn offset(x: u8, y: u8) -> usize {
        usize::from(y) * usize::from(Self::WIDTH) + usize::from(x)
    }

    pub(super) fn tile(&self, x: u8, y: u8) -> Tile {
        let cell = self.0[Self::offset(x, y)];
        #[cfg(test)]
        {
            Tile::from_byte(cell)
        }
        #[cfg(not(test))]
        {
            cell
        }
    }

    pub(super) fn set(&mut self, x: u8, y: u8, tile: Tile) {
        #[cfg(test)]
        let tile = tile.byte();
        self.0[Self::offset(x, y)] = tile;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pickup {
    Egg,
    Grain,
}

impl Pickup {
    pub(super) fn sprite(self) -> u8 {
        match self {
            Self::Egg => 3,
            Self::Grain => 4,
        }
    }
    pub(super) fn colour(self) -> SpriteColour {
        match self {
            Self::Egg => SpriteColour::YELLOW,
            Self::Grain => SpriteColour::MAGENTA,
        }
    }
}

#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[repr(u8)]
pub(super) enum Tile {
    Empty,
    Platform,
    Ladder,
    PlatformLadder,
    Item(Pickup, u8),
}

impl Tile {
    pub(super) fn with_ladder(self) -> Self {
        if self == Self::Empty {
            Self::Ladder
        } else {
            Self::PlatformLadder
        }
    }

    pub(super) fn platform(self) -> bool {
        matches!(self, Self::Platform | Self::PlatformLadder)
    }

    pub(super) fn ladder(self) -> bool {
        matches!(self, Self::Ladder | Self::PlatformLadder)
    }

    pub(super) fn terrain_sprite(self) -> Option<u8> {
        match self {
            Self::Platform => Some(1),
            Self::Ladder => Some(2),
            Self::PlatformLadder => Some(3),
            Self::Empty | Self::Item(..) => None,
        }
    }
}

#[cfg(test)]
impl Tile {
    fn from_byte(value: u8) -> Self {
        match value {
            0 => Self::Empty,
            1 => Self::Platform,
            2 => Self::Ladder,
            3 => Self::PlatformLadder,
            _ if value & 12 == 4 => Self::Item(Pickup::Egg, value >> 4),
            _ => Self::Item(Pickup::Grain, value >> 4),
        }
    }

    pub(super) fn byte(self) -> u8 {
        match self {
            Self::Empty => 0,
            Self::Platform => 1,
            Self::Ladder => 2,
            Self::PlatformLadder => 3,
            Self::Item(Pickup::Egg, index) => (index << 4) | 4,
            Self::Item(Pickup::Grain, index) => (index << 4) | 8,
        }
    }
}
