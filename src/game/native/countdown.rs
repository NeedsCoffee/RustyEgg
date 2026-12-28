//! Three decimal digits drive both clocks. The actor schedule advances time and end-of-level awards consume bonus.

use super::super::ranking::Award;
#[cfg(not(test))]
use super::Phase::{self, AwardBonus, ContinueBonus, NextLevel};
#[cfg(test)]
use super::Phase::{self, *};
use super::requests::sound;
use super::scores::{add_score, draw_digit};
use super::stages::award_life;
#[cfg(test)]
use super::trace_sites as sites;
use super::{Game, timing};
use crate::game::state::SpriteColour;

/// Select timer or remaining bonus.
#[derive(Clone, Copy)]
enum Counter {
    Timer,
    Bonus,
}

impl Counter {
    /// Borrow the selected working digits.
    fn digits(self, game: &mut Game) -> &mut [u8; 3] {
        match self {
            Self::Timer => &mut game.state.timer,
            Self::Bonus => &mut game.state.bonus,
        }
    }

    /// Find the first HUD digit for this counter.
    const fn column(self) -> u8 {
        match self {
            Self::Timer => super::stages::TIMER_X,
            Self::Bonus => super::stages::BONUS_X,
        }
    }
}

/// One decimal replacement during a borrow chain.
struct DigitChange {
    index: usize,
    old: u8,
    new: u8,
}

// Only trailing zeroes and the first nonzero digit change, right to left.
/// Generate changes from units to the first nonzero digit.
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

/// Redraw affected digits and report whether all three are zero.
fn countdown(g: &mut Game, counter: Counter) -> bool {
    #[cfg(test)]
    let (call, draw) = match counter {
        Counter::Timer => sites::TIMER,
        Counter::Bonus => sites::BONUS,
    };
    g.cycles += 5;
    for DigitChange { index, old, new } in decrement(*counter.digits(g)) {
        let x = counter.column() + 5 * u8::try_from(index).unwrap();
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

/// Consume freeze first, then tick time and reduce bonus every fifth count.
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
    #[cfg(test)]
    if g.state.timer[2] != 0 {
        g.c = g.a >= 5;
        g.nz(g.a.wrapping_sub(5));
    }
    match g.state.timer[2] {
        0 => g.cycles += 0,
        5 => g.cycles += 4,
        _ => {
            g.cycles += 10;
            return;
        }
    }
    g.cycles += 6;
    snapshot!(g, a = g.nz(g.state.bonus_done));
    if g.state.bonus_finished() {
        g.cycles += 6;
    } else {
        g.cycles += 1;
        decrement_bonus(g);
    }
}

/// Latch exhaustion when the last bonus unit is removed.
fn decrement_bonus(g: &mut Game) {
    if countdown(g, Counter::Bonus) {
        g.state.finish_bonus();
        #[cfg(test)]
        g.nz(g.state.bonus_done);
        g.cycles += 5;
    } else {
        g.cycles += 2;
    }
    g.cycles += 6;
}

/// Choose another award or leave for the next level.
pub(super) fn check_bonus(g: &mut Game, phase: Phase) -> Phase {
    snapshot!(g, a = g.nz(g.state.bonus_done));
    let finished = g.state.bonus_finished();
    g.cycles += 5 + u64::from(finished != (phase == ContinueBonus));
    if finished { NextLevel } else { AwardBonus }
}

/// Credit ten points, debit bonus, apply lives and sound every fifth unit.
pub(super) fn award_bonus(g: &mut Game) -> Phase {
    snapshot!(g, a = 1, x = 6);
    traced!(sites::AWARD_BONUS_TO_ADD_SCORE, add_score(g, Award::Bonus));
    traced!(sites::AWARD_BONUS_TO_DECREMENT_BONUS, decrement_bonus(g));
    traced!(sites::AWARD_BONUS_TO_AWARD_LIFE, award_life(g));
    g.cycles += 27;
    snapshot!(g, a = g.nz(g.state.bonus[2]));
    #[cfg(test)]
    if g.state.bonus[2] != 0 {
        g.c = g.a >= 5;
        g.nz(g.a.wrapping_sub(5));
    }
    match g.state.bonus[2] {
        0 => g.cycles += 1,
        5 => g.cycles += 4,
        _ => {
            g.cycles += 5;
            return ContinueBonus;
        }
    }
    sound(g, super::sound::bonus_note(), ContinueBonus)
}
