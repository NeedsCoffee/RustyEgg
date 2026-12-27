use super::Game;
use super::Phase::{self, *};
use super::actors::{animate_lift, collisions, update_birds};
use super::requests::{FixedKey, poll_key};
use super::stages::award_life;

pub(super) fn read_clock(g: &mut Game) -> Phase {
    // Host pacing has already accounted for the wait. Reading and resetting
    // the clock takes 44 cycles, followed by six to resume play.
    #[cfg(test)]
    {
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
    g.transition(CheckDeath, 50)
}

pub(super) fn poll_pause(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(Move);
    g.cycles += 6;
    poll_key(g, FixedKey::Pause, CheckPause)
}

pub(super) fn move_player(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(PlayFootstep);
    g.cycles += 6;
    super::movement::move_player(g)
}

pub(super) fn play_footstep(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(UpdateActors);
    g.cycles += 6;
    super::sound::movement_sound(g)
}

pub(super) fn update_actors(g: &mut Game) -> Phase {
    traced!(10728, animate_lift(g));
    traced!(10731, update_birds(g));
    traced!(10734, award_life(g));
    traced!(10737, collisions(g));
    #[cfg(test)]
    g.trace_call(CheckDeath);
    g.cycles += 30;
    ReadClock
}

pub(super) fn check_death(g: &mut Game) -> Phase {
    if g.state.is_dead() {
        g.cycles += 7;
        return Death;
    }
    snapshot!(g, c = g.state.y >= 17);
    if g.state.y < 17 {
        g.cycles += 14;
        return Death;
    }
    g.cycles += 12;
    CheckLevel
}

pub(super) fn check_level(g: &mut Game) -> Phase {
    snapshot!(g, a = g.nz(g.state.eggs));
    if g.state.eggs == 0 {
        g.cycles += 6;
        return StartBonus;
    }
    snapshot!(g, a = g.nz(g.state.input.0));
    if g.state.input.quit() {
        g.cycles += 12;
        Attract
    } else {
        g.cycles += 13;
        Input
    }
}
