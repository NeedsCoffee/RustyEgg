use super::assets::SpriteId;
use bytemuck::Zeroable;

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
    pub(super) const fn faces_right(self) -> bool {
        matches!(self, Self::Right | Self::RightFlap)
    }

    pub(super) const fn flap(self, right: bool) -> Self {
        match (right, self) {
            (true, Self::Right | Self::Left) => Self::RightFlap,
            (false, Self::Right | Self::Left) => Self::LeftFlap,
            (true, _) => Self::Right,
            (false, _) => Self::Left,
        }
    }

    pub(super) const fn sprite(self) -> SpriteId {
        match self {
            Self::Right => SpriteId::from_code(15),
            Self::RightFlap => SpriteId::from_code(16),
            Self::Left => SpriteId::from_code(17),
            Self::LeftFlap => SpriteId::from_code(18),
        }
    }
}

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
    pub(super) fn spawn(&mut self) {
        *self = Self {
            x: 4,
            y: 204,
            free: self.free,
            ..Self::default()
        };
    }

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
    pub(super) fn reset(&mut self) {
        self.y = [8, 90];
        self.second = Default::default();
    }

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

    pub(super) fn next_height(self) -> (u8, bool) {
        let height = self.y[self.moving_slot()].wrapping_add(2);
        let reset = height == 224;
        (if reset { 6 } else { height }, reset)
    }

    pub(super) fn advance(&mut self, height: u8) {
        self.y[self.moving_slot()] = height;
        self.second = !self.second;
    }
}
