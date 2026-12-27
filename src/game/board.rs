use bytemuck::Zeroable;
use std::ops::{Index, IndexMut};

// The original board occupies two pages, including padding after the last row.
#[repr(transparent)]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, derive(bytemuck::Pod))]
pub(super) struct Board([Tile; 512]);

impl Board {
    pub(super) const WIDTH: u8 = 20;
    pub(super) const HEIGHT: u8 = 25;

    pub(super) fn clear(&mut self) {
        self.0.fill(Tile::EMPTY);
    }

    pub(super) fn offset(x: u8, y: u8) -> usize {
        usize::from(y) * usize::from(Self::WIDTH) + usize::from(x)
    }
}

impl Index<(u8, u8)> for Board {
    type Output = Tile;

    fn index(&self, (x, y): (u8, u8)) -> &Tile {
        &self.0[Self::offset(x, y)]
    }
}

impl IndexMut<(u8, u8)> for Board {
    fn index_mut(&mut self, (x, y): (u8, u8)) -> &mut Tile {
        &mut self.0[Self::offset(x, y)]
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
    pub(super) fn colour(self) -> u8 {
        match self {
            Self::Egg => 2,
            Self::Grain => 8,
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Tile(pub(super) u8);

impl Tile {
    pub(super) const EMPTY: Self = Self(0);
    pub(super) const PLATFORM: Self = Self(1);
    pub(super) fn with_ladder(self) -> Self {
        Self(2 | u8::from(self != Self::EMPTY))
    }
    pub(super) fn platform(self) -> bool {
        self.0 & 1 != 0
    }
    pub(super) fn ladder(self) -> bool {
        self.0 & 2 != 0
    }
    pub(super) fn item(kind: Pickup, index: u8) -> Self {
        Self(
            (index << 4)
                | match kind {
                    Pickup::Egg => 4,
                    Pickup::Grain => 8,
                },
        )
    }
    pub(super) fn pickup(self) -> Option<Pickup> {
        match self.0 & 12 {
            0 => None,
            4 => Some(Pickup::Egg),
            _ => Some(Pickup::Grain),
        }
    }
    pub(super) fn item_index(self) -> u8 {
        self.0 >> 4
    }
}
