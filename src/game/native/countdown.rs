use super::{Game, scores::draw_digit, timing};
use crate::game::state::SpriteColour;

#[derive(Clone, Copy)]
enum Counter {
    Timer,
    Bonus,
}

impl Counter {
    fn digits(self, game: &mut Game) -> &mut [u8; 3] {
        match self {
            Self::Timer => &mut game.state.timer,
            Self::Bonus => &mut game.state.bonus,
        }
    }

    fn column(self) -> u8 {
        match self {
            Self::Timer => 145,
            Self::Bonus => 102,
        }
    }
}

struct DigitChange {
    index: usize,
    old: u8,
    new: u8,
}

// Only trailing zeroes and the first nonzero digit change, right to left.
fn decrement(digits: [u8; 3]) -> impl Iterator<Item = DigitChange> {
    let first = digits.iter().rposition(|&digit| digit != 0).unwrap_or(0);
    (first..digits.len()).rev().map(move |index| {
        let old = digits[index];
        DigitChange {
            index,
            old,
            new: if old == 0 { 9 } else { old - 1 },
        }
    })
}

fn countdown(g: &mut Game, counter: Counter) -> bool {
    #[cfg(test)]
    let (call, draw) = match counter {
        Counter::Timer => (9902, 10003),
        Counter::Bonus => (9954, 10022),
    };
    g.cycles += 5;
    for DigitChange { index, old, new } in decrement(*counter.digits(g)) {
        let x = counter.column() + 5 * index as u8;
        #[cfg(test)]
        {
            g.state.index = index as u8;
            g.call(call);
        }
        // XOR removes the previous digit before drawing its replacement.
        snapshot!(g, a = old, x = x, y = 231);
        traced!(draw, draw_digit(g, x, 231, old));
        #[cfg(test)]
        {
            g.sp = g.sp.wrapping_add(2);
            let value = old.wrapping_sub(1);
            g.push(u8::from(g.c) | (u8::from(value == 0) << 1) | (value & 128));
            g.call(call + 14);
        }
        counter.digits(g)[index] = new;
        snapshot!(g, a = new, x = x, y = 231);
        traced!(draw, draw_digit(g, x, 231, new));
        #[cfg(test)]
        {
            g.sp = g.sp.wrapping_add(2);
            g.pop();
            g.state.index = (index as u8).wrapping_sub(1);
        }
        g.cycles += timing::countdown_digit(old);
    }
    let digits = *counter.digits(g);
    snapshot!(g, a = g.nz(digits.iter().sum()), c = false);
    g.cycles += 13;
    digits == [0; 3]
}

pub(super) fn advance_clock(g: &mut Game) {
    g.state.colour = SpriteColour::MAGENTA;
    snapshot!(g, a = g.state.freeze);
    g.cycles += 10;
    if g.state.freeze != 0 {
        g.state.freeze -= 1;
        #[cfg(test)]
        g.nz(g.state.freeze);
        g.cycles += 11;
        return;
    }
    g.cycles += 1;
    if countdown(g, Counter::Timer) {
        g.state.record_death();
        #[cfg(test)]
        g.nz(g.state.dead);
        g.cycles += 11;
        return;
    }
    g.cycles += 6;
    snapshot!(g, a = g.nz(g.state.timer[2]));
    if g.state.timer[2] != 0 {
        #[cfg(test)]
        {
            g.c = g.a >= 5;
            g.nz(g.a.wrapping_sub(5));
        }
        g.cycles += 4;
        if g.state.timer[2] != 5 {
            g.cycles += 6;
            return;
        }
    }
    g.cycles += 6;
    snapshot!(g, a = g.nz(g.state.bonus_done));
    if !g.state.bonus_finished() {
        g.cycles += 1;
        decrement_bonus(g);
    } else {
        g.cycles += 6;
    }
}
pub(super) fn decrement_bonus(g: &mut Game) {
    if countdown(g, Counter::Bonus) {
        #[cfg(test)]
        {
            g.state.bonus_done = g.state.bonus_done.wrapping_add(1);
        }
        #[cfg(not(test))]
        {
            g.state.bonus_done = true;
        }
        #[cfg(test)]
        g.nz(g.state.bonus_done);
        g.cycles += 5;
    } else {
        g.cycles += 2;
    }
    g.cycles += 6;
}
