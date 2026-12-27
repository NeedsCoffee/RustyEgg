use super::super::ranking::Award;
use super::countdown::decrement_bonus;
use super::requests::sound;
use super::scores::add_score;
use super::stages::award_life;
#[cfg(test)]
use super::trace_sites as sites;

use super::Game;
#[cfg(not(test))]
use super::Phase::{self, AwardBonus, ContinueBonus, NextLevel};
#[cfg(test)]
use super::Phase::{self, *};

pub(super) fn check_bonus(g: &mut Game, phase: Phase) -> Phase {
    snapshot!(g, a = g.nz(g.state.bonus_done));
    let finished = g.state.bonus_finished();
    g.cycles += 5 + u64::from(finished != (phase == ContinueBonus));
    if finished { NextLevel } else { AwardBonus }
}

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
