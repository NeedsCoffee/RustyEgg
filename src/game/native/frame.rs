//! Frame boundaries are ordered. Resolve fatal contact before level completion and completion before quit.

use super::Game;
#[cfg(not(test))]
use super::Phase::{self, Attract, CheckLevel, CheckPause, Death, Input, ReadClock, StartBonus};
#[cfg(test)]
use super::Phase::{self, *};
use super::actors::{animate_lift, collisions, update_birds};
use super::requests::{FixedKey, poll_key};
use super::stages::award_life;
#[cfg(test)]
use super::trace_sites as sites;

/// Mirror the reference clock read and reset for comparison.
#[cfg(test)]
pub(super) fn trace_clock(g: &mut Game) {
    g.call(CheckClock.address() - 1);
    g.resume();
    g.call(EndClock.address() - 1);
    g.resume();
    g.c = true;
    g.state.clock = [0; 2];
    g.a = 4;
    g.x = 0;
    g.y = g.nz(0);
}

/// Begin a live update by checking the fixed pause key.
pub(super) fn poll_pause(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(Move);
    g.cycles += 6;
    poll_key(g, FixedKey::Pause, CheckPause)
}

/// Move lifts, dispatch one scheduled update, grant lives and check contacts before timekeeping.
pub(super) fn update_actors(g: &mut Game) -> Phase {
    traced!(sites::UPDATE_ACTORS_TO_ANIMATE_LIFT, animate_lift(g));
    traced!(sites::UPDATE_ACTORS_TO_UPDATE_BIRDS, update_birds(g));
    traced!(sites::UPDATE_ACTORS_TO_AWARD_LIFE, award_life(g));
    traced!(sites::UPDATE_ACTORS_TO_COLLISIONS, collisions(g));
    #[cfg(test)]
    g.trace_call(CheckDeath);
    g.cycles += 30;
    ReadClock
}

/// Resolve a latched death or a player whose feet passed below the screen.
pub(super) fn check_death(g: &mut Game) -> Phase {
    let already_dead = g.state.is_dead();
    let next = if already_dead {
        Death
    } else {
        let above_floor = g.state.motion.y >= super::movement::FOOT_OFFSET;
        snapshot!(g, c = above_floor);
        if above_floor { CheckLevel } else { Death }
    };
    g.cycles += super::timing::death_check(next, already_dead);
    next
}

/// Choose bonus, attract mode or another input scan in priority order.
pub(super) fn check_level(g: &mut Game) -> Phase {
    snapshot!(g, a = g.nz(g.state.eggs));
    let next = if g.state.eggs == 0 {
        StartBonus
    } else {
        snapshot!(g, a = g.nz(g.state.input.raw()));
        if g.state.input.quit() { Attract } else { Input }
    };
    g.cycles += super::timing::level_check(next);
    next
}
