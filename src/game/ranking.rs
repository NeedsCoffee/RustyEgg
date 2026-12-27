use bytemuck::Zeroable;
// The on-disk ranking format stores eight decimal digits followed by eight name bytes.
#[repr(transparent)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score {
    pub digits: [u8; 8],
}

impl Score {
    pub(super) fn add_digit(&mut self, place: usize, points: u8) -> (u8, u8, bool) {
        let old = self.digits[place];
        let sum = old.wrapping_add(points);
        let carry = sum >= 10;
        let digit = if carry { sum - 10 } else { sum };
        self.digits[place] = digit;
        (old, digit, carry)
    }
}

#[repr(C)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub struct Ranking {
    pub score: Score,
    pub name: [u8; 8],
}
