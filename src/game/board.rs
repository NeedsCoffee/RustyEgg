use bytemuck::Zeroable;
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
