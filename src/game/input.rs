use bytemuck::Zeroable;

#[repr(transparent)]
#[derive(Default, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Controls(pub(super) u8);

impl Controls {
    const RIGHT: u8 = 1;
    const LEFT: u8 = 2;
    const DOWN: u8 = 4;
    const UP: u8 = 8;
    const JUMP: u8 = 16;
    pub(super) const QUIT: Self = Self(128);

    pub(super) fn press(&mut self, index: usize) {
        self.0 |= 1 << index;
    }
    pub(super) fn idle(self) -> bool {
        self.0 == 0
    }
    pub(super) fn quit(self) -> bool {
        self.0 & Self::QUIT.0 != 0
    }
    pub(super) fn jump(self) -> bool {
        self.0 & Self::JUMP != 0
    }
    pub(super) fn directions(self) -> u8 {
        self.0 & (Self::RIGHT | Self::LEFT | Self::DOWN | Self::UP)
    }
    pub(super) fn movement(self) -> (i8, i8) {
        let pressed = |key| i8::from(self.0 & key != 0);
        (
            pressed(Self::RIGHT) - pressed(Self::LEFT),
            2 * (pressed(Self::UP) - pressed(Self::DOWN)),
        )
    }
}
