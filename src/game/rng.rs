//! Deterministic hen choices depend on both the seed and the exact number of draws.

use bytemuck::Zeroable;
/// 32-bit shift register represented as big-endian bytes in comparison builds.
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct GameRng(#[cfg(test)] [u8; 4], #[cfg(not(test))] u32);

impl GameRng {
    /// Restore the same starting sequence for each round.
    pub(super) const fn reset(&mut self) {
        self.set(0x7676_7676);
    }

    /// Store the seed in the representation required by this build.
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

    /// Recover the full register with its original byte order.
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

    /// Read the leading byte without consuming a draw.
    pub(super) const fn byte(self) -> u8 {
        (self.seed() >> 24) as u8
    }

    /// Shift in the XOR feedback bit and return the new leading byte.
    pub(super) const fn advance(&mut self) -> u8 {
        // The two feedback taps are bits 6 and 3 of the leading byte.
        let seed = self.seed();
        let feedback = ((seed >> 30) ^ (seed >> 27)) & 1;
        self.set((seed << 1) | feedback);
        self.byte()
    }
}
