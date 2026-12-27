use bytemuck::Zeroable;

#[repr(transparent)]
#[derive(Default, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Schedule(pub(super) u8);

#[derive(Clone, Copy)]
pub(super) enum Update {
    Hen,
    Clock,
    Duck,
}

impl Schedule {
    pub(super) fn advance(&mut self) -> Update {
        use Update::*;
        const ROTATION: [Update; 8] = [Hen, Hen, Hen, Clock, Hen, Hen, Hen, Duck];
        let update = ROTATION[usize::from(self.0)];
        self.0 = (self.0 + 1) % ROTATION.len() as u8;
        update
    }
    pub(super) fn footstep_due(self) -> bool {
        self.0.is_multiple_of(2)
    }
}
