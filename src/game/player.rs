use super::{Score, board::Pickup};
use bytemuck::Zeroable;
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct PlayerRecord {
    #[cfg(not(test))]
    pub(super) lives: u8,
    #[cfg(not(test))]
    pub(super) level: u8,
    pub(super) score: Score,
    pub(super) bonus: [u8; 3],
    #[cfg(not(test))]
    pub(super) bonus_done: bool,
    #[cfg(test)]
    pub(super) bonus_done: u8,
    #[cfg(test)]
    reserved: [u8; 4],
    #[cfg(test)]
    pickups: [[u8; 16]; 2],
    #[cfg(not(test))]
    pickups: [[bool; 16]; 2],
    #[cfg(test)]
    spare: [u8; 16],
}

impl PlayerRecord {
    pub(super) fn reset_pickups(&mut self) {
        self.pickups = Default::default();
    }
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
