use bytemuck::Zeroable;

#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Default, Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct Schedule {
    hen: u8,
    last: u8,
    tick: u8,
}

#[derive(Clone, Copy)]
pub(super) enum Update {
    Hen { index: u8, restarted: bool },
    Clock,
    Duck,
}

impl Schedule {
    #[cfg(test)]
    pub(super) fn tick(self) -> u8 {
        self.tick
    }
    pub(super) fn new(difficulty: u8) -> Self {
        // Empty slots still consume a turn on levels with fewer hens.
        Self {
            last: if difficulty < 4 { 8 } else { 5 },
            ..Self::default()
        }
    }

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

    pub(super) const fn footstep_due(self) -> bool {
        self.tick.is_multiple_of(2)
    }
}
