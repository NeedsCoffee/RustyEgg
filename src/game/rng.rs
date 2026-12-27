use bytemuck::Zeroable;
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct GameRng(#[cfg(test)] [u8; 4], #[cfg(not(test))] u32);

impl GameRng {
    pub(super) const fn reset(&mut self) {
        self.set(0x7676_7676);
    }
    const fn set(&mut self, seed: u32) {
        #[cfg(test)]
        {
            self.0 = seed.to_be_bytes();
        }
        #[cfg(not(test))]
        {
            self.0 = seed;
        }
    }
    pub(super) const fn seed(self) -> u32 {
        #[cfg(test)]
        {
            u32::from_be_bytes(self.0)
        }
        #[cfg(not(test))]
        {
            self.0
        }
    }
    pub(super) const fn byte(self) -> u8 {
        (self.seed() >> 24) as u8
    }
    pub(super) const fn advance(&mut self) -> u8 {
        // The two feedback taps are bits 6 and 3 of the leading byte.
        let seed = self.seed();
        let feedback = ((seed >> 30) ^ (seed >> 27)) & 1;
        self.set((seed << 1) | feedback);
        self.byte()
    }
}
