use bytemuck::Zeroable;
// The comparison image stores eight decimal digits followed by eight name bytes.
#[repr(transparent)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq, PartialOrd, Ord)]
pub struct Score {
    pub digits: [u8; 8],
}

const TENS: u8 = 6;
const HUNDREDS: u8 = 5;
const LIFE_PLACE: u8 = 3;

#[derive(Clone, Copy)]
pub(super) enum Award {
    Bonus,
    Grain,
    Egg { level: u8 },
}

pub(super) struct DigitChange {
    pub(super) place: u8,
    pub(super) old: u8,
    pub(super) digit: u8,
    pub(super) carry: bool,
}

impl DigitChange {
    pub(super) const fn earns_life(&self) -> bool {
        self.place == LIFE_PLACE
    }
}

impl Score {
    #[must_use]
    pub fn from_digits(digits: [u8; 8]) -> Option<Self> {
        digits
            .iter()
            .all(|&digit| digit < 10)
            .then_some(Self { digits })
    }

    // Redraw from right to left, including a carry out of the hidden digits.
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
            let sum = if old < 10 {
                old + points
            } else {
                old.wrapping_add(points)
            };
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

#[repr(C)]
#[derive(Default, Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub struct Ranking {
    pub score: Score,
    pub name: [u8; 8],
}
