use super::Note;
use super::actors::decrement_bonus;
use super::requests::sound;
use super::scores::add_score;
use super::stages::award_life;

use super::Game;
use super::Phase::{self, *};

pub(super) fn run_bonus(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        StartBonus | ContinueBonus => {
            snapshot!(g, a = g.nz(g.state.bonus_done));
            g.cycles += 5 + u64::from((!g.state.bonus_finished()) == (phase == ContinueBonus));
            if !g.state.bonus_finished() {
                AwardBonus
            } else {
                NextLevel
            }
        }
        AwardBonus => {
            snapshot!(g, a = 1, x = 6);
            traced!(10772, add_score(g, 6, 1));
            traced!(10775, decrement_bonus(g));
            traced!(10778, award_life(g));
            g.cycles += 27;
            snapshot!(g, a = g.nz(g.state.bonus[2]));
            if g.state.bonus[2] == 0 {
                g.cycles += 1;
            } else {
                #[cfg(test)]
                {
                    g.c = g.a >= 5;
                    g.nz(g.a.wrapping_sub(5));
                }
                g.cycles += 4;
                if g.state.bonus[2] != 5 {
                    g.cycles += 1;
                    return ContinueBonus;
                }
            }
            sound(
                g,
                Note {
                    channel: 16,
                    envelope: 1,
                    pitch: 4,
                    duration: 1,
                },
                ContinueBonus,
            )
        }
        _ => unreachable!(),
    }
}
