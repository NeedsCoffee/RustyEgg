//! Decimal score arithmetic shared by the HUD and high-score table. Digit order also determines ranking.

use bytemuck::Zeroable;
// The comparison image stores eight decimal digits followed by eight name bytes.
/// Eight unpacked decimal digits, most significant first.
#[repr(transparent)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score {
    /// Unpacked values 0 through 9, with units last.
    pub digits: [u8; 8],
}

const TENS: u8 = 6;
const HUNDREDS: u8 = 5;
const LIFE_PLACE: u8 = 3;

/// Source of points, with zero-based level for eggs.
#[derive(Clone, Copy)]
pub(super) enum Award {
    Bonus,
    Grain,
    Egg { level: u8 },
}

/// One redraw in the carry chain, including the digit being erased.
pub(super) struct DigitChange {
    pub(super) place: u8,
    pub(super) old: u8,
    pub(super) digit: u8,
    pub(super) carry: bool,
}

impl DigitChange {
    /// Whether the carry reached the ten-thousands place.
    pub(super) const fn earns_life(&self) -> bool {
        self.place == LIFE_PLACE
    }
}

impl Score {
    /// Reject any byte outside the decimal range.
    #[must_use]
    pub fn from_digits(digits: [u8; 8]) -> Option<Self> {
        digits
            .iter()
            .all(|&digit| digit < 10)
            .then_some(Self { digits })
    }

    // Redraw from right to left, including a carry out of the hidden digits.
    /// Apply points and return affected digits in right-to-left redraw order.
    pub(super) fn award(&mut self, award: Award) -> impl Iterator<Item = DigitChange> + use<> {
        let (start, mut points) = match award {
            Award::Bonus => (TENS, 1),
            Award::Grain => (TENS, 5),
            Award::Egg { level } => (HUNDREDS, (level / 4 + 1).min(10)),
        };
        let mut changes = [const { None }; 8];
        for place in (0..=start).rev() {
            let index = usize::from(place);
            let old = self.digits[index];
            let sum = old.wrapping_add(points);
            let carry = sum >= 10;
            let digit = if carry { sum - 10 } else { sum };
            self.digits[index] = digit;
            changes[index] = Some(DigitChange {
                place,
                old,
                digit,
                carry,
            });
            if !carry {
                break;
            }
            points = 1;
        }
        changes.into_iter().rev().flatten()
    }
}

/// Fixed-width score and name as stored in the ten-row table.
#[repr(C)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub struct Ranking {
    /// Decimal ranking key, highest first.
    pub score: Score,
    /// Eight BBC character bytes including trailing spaces.
    pub name: [u8; 8],
}
