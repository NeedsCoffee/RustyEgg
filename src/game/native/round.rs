//! Round lifecycle and turn rotation. Active progress must be saved before another player is loaded.

use super::super::state::GameState;
use super::Action;
use super::Caption;
use super::Game;
use super::Hen;
#[cfg(not(test))]
use super::Phase::{
    self, AnnouncePlayer, Attract, ClearGameOver, DeathSound, NextPlayer, PlacePlayer, Ready,
    RetirePlayer, Spawn, StartLevel,
};
#[cfg(test)]
use super::Phase::{self, *};
use super::actors::{draw_bird, draw_hen, draw_player};
use super::drawing::{draw_caption, show_player_number};
use super::requests::{await_host, wait};
use super::stages::{draw_level, draw_life};
#[cfg(test)]
use super::trace_sites as sites;
use crate::game::state::SpriteColour;

/// Draw the ready message and current player number.
pub(super) fn announce_player(g: &mut Game) -> Phase {
    at_site!(
        g,
        sites::ANNOUNCE_PLAYER_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::GetReady)
    );
    at_site!(
        g,
        sites::ANNOUNCE_PLAYER_SITE_DRAW_CAPTION_2,
        draw_caption(g, Caption::Player)
    );
    at_site!(
        g,
        sites::ANNOUNCE_PLAYER_SITE_SHOW_PLAYER_NUMBER,
        show_player_number(g)
    );
    g.cycles += 33;
    Ready
}

/// Pause before building the board.
pub(super) fn ready(g: &mut Game) -> Phase {
    wait(g, 20, StartLevel)
}

/// Reset transient state, rebuild the layout and remember the play destination.
pub(super) fn start_level(g: &mut Game) -> Phase {
    traced!(sites::START_LEVEL_TO_RESET_STATE, reset_state(g));
    traced!(sites::START_LEVEL_TO_DRAW_LEVEL, draw_level(g));
    let next = super::super::phase::SpawnDestination::Play;
    g.pending.spawn = Some(next);
    #[cfg(test)]
    g.trace_call(next.resume());
    g.cycles += 18;
    Spawn
}

/// Cross the keyboard barrier before resuming the requested phase.
pub(super) fn clear_escape(g: &mut Game, next: Phase) -> Phase {
    snapshot!(g, a = g.nz(124));
    await_host(g, super::Request::KeyboardBarrier, next, 8)
}

/// Advance the wrapping level and reset only level-specific progress.
pub(super) fn next_level(g: &mut Game) -> Phase {
    g.state.level = g.state.level_number();
    traced!(sites::NEXT_LEVEL_TO_SAVE_PLAYER, save_player(g));
    traced!(sites::NEXT_LEVEL_TO_INIT_PLAYER, init_player(g));
    traced!(sites::NEXT_LEVEL_TO_LOAD_PLAYER, load_player(g));
    g.cycles += 26;
    StartLevel
}

/// Save the current turn before submitting death sounds.
pub(super) fn begin_death(g: &mut Game) -> Phase {
    traced!(sites::BEGIN_DEATH_TO_SAVE_PLAYER, save_player(g));
    snapshot!(g, x = 176, y = 47);
    #[cfg(test)]
    g.trace_call(LoseLife);
    g.cycles += 16;
    DeathSound
}

/// Debit one life and either rotate or show game over.
pub(super) fn lose_life(g: &mut Game) -> Phase {
    let lives = g.state.active_lives_mut();
    *lives = lives.wrapping_sub(1);
    if *lives != 0 {
        g.cycles += 12;
        return NextPlayer;
    }
    at_site!(
        g,
        sites::LOSE_LIFE_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::GameOver)
    );
    at_site!(
        g,
        sites::LOSE_LIFE_SITE_DRAW_CAPTION_2,
        draw_caption(g, Caption::Player)
    );
    at_site!(
        g,
        sites::LOSE_LIFE_SITE_SHOW_PLAYER_NUMBER,
        show_player_number(g)
    );
    g.cycles += 44;
    wait(g, 10, ClearGameOver)
}

/// Leave rankings visible before retiring the player.
pub(super) fn show_ranking(g: &mut Game) -> Phase {
    wait(g, 5, RetirePlayer)
}

/// Return to attract mode only after every player has finished.
pub(super) fn retire_player(g: &mut Game) -> Phase {
    g.state.active_players -= 1;
    if g.state.active_players == 0 {
        g.cycles += 11;
        Attract
    } else {
        g.cycles += 7;
        NextPlayer
    }
}

/// Inspect one slot per transition, skipping absent and eliminated players.
pub(super) fn next_player(g: &mut Game) -> Phase {
    use super::timing::TurnSlot;
    // Inactive slots still consume a turn in the rotation.
    let next = (g.state.player + 1) % GameState::PLAYER_SLOTS;
    g.state.player = next;
    if next >= g.state.player_count {
        g.cycles += TurnSlot::Inactive.cycles();
        return NextPlayer;
    }
    if g.state.lives(next) == 0 {
        g.cycles += TurnSlot::Eliminated.cycles();
        return NextPlayer;
    }
    traced!(sites::NEXT_PLAYER_TO_LOAD_PLAYER, load_player(g));
    g.cycles += TurnSlot::Playing.cycles();
    AnnouncePlayer
}

/// Set the starting pose and resume the saved play or demo continuation.
pub(super) fn place_player(g: &mut Game) -> Phase {
    g.state.motion.place_at_spawn();
    g.state.set_pose(super::PlayerPose::Right);
    snapshot!(g, a = 6);
    traced!(sites::PLACE_PLAYER_TO_DRAW_PLAYER, draw_player(g));
    g.state.motion.align_at_spawn();
    g.state.set_action(Action::Walk);
    g.state.face(super::Facing::Right);
    traced!(sites::PLACE_PLAYER_TO_DRAW_LIFE, draw_life(g));
    let next = g.pending.spawn.take().expect("spawn destination");
    g.transition(next.resume(), 59)
}

/// Start lift and birds according to difficulty before placing the player.
pub(super) fn spawn(g: &mut Game) -> Phase {
    if g.state.has_lift() {
        g.state.lift.reset();
        g.state.colour = SpriteColour::YELLOW;
        #[cfg(test)]
        let mut calls = sites::LIFT_SPAWN.into_iter();
        for height in g.state.lift.y {
            #[cfg(test)]
            let call = calls.next().unwrap();
            at_site!(g, call, super::actors::draw_lift(g, height));
        }
        g.cycles += 77;
    } else {
        g.cycles += 6;
    }
    g.state.duck.spawn();
    snapshot!(g, a = 0);
    traced!(sites::SPAWN_TO_DRAW_BIRD, draw_bird(g));
    let difficulty = g.state.difficulty;
    g.state.hen_count = match difficulty {
        0 | 2 => g.state.hen_count,
        1 => 0,
        _ => 5,
    };
    g.cycles += 45 + 4 * u64::from(difficulty == 1 || difficulty >= 3);
    for i in 0..g.state.hen_count {
        #[cfg(test)]
        {
            g.state.index = i;
        }
        let index = usize::from(i);
        let hen = g.state.hen(index);
        g.state.set_hen(
            index,
            Hen {
                x: hen.col.wrapping_mul(super::Board::TILE_SIZE),
                y: hen
                    .row
                    .wrapping_mul(super::Board::TILE_SIZE)
                    .wrapping_add(20),
                phase: super::HenPhase::Choose,
                pose: super::super::actors::HenPose::default(),
                direction: super::Direction::Right,
                ..hen
            },
        );
        traced!(sites::SPAWN_TO_DRAW_HEN, draw_hen(g, index));
        g.cycles += 75;
    }
    snapshot!(g, x = g.state.hen_count);
    #[cfg(test)]
    {
        g.state.index = g.state.hen_count;
    }
    snapshot!(g, c = true);
    g.cycles += 15;
    wait(g, 3, PlacePlayer)
}

// Each player keeps a score, bonus and list of collected objects between turns.

/// Reset item flags and seed the new level bonus without clearing score.
pub(super) fn init_player(g: &mut Game) {
    let bonus = g.state.level_number();
    let record = g.state.active_record_mut();
    record.turn.bonus[0] = bonus.min(9);
    record.turn.bonus[1..].fill(0);
    record.turn.bonus_done = Default::default();
    record.reset_pickups();
    snapshot!(g, c = bonus >= 10);
    g.cycles += 330 + u64::from(bonus >= 10);
    snapshot!(g, x = (g.state.player << 6) + 16, y = 0, a = g.nz(0));
}

/// Restore working state and charge slot-dependent addressing.
pub(super) fn load_player(g: &mut Game) {
    let player = g.state.player;
    g.state.load_turn();
    #[cfg(test)]
    {
        g.state.record = player << 6;
    }
    g.cycles += 276 + 7 * u64::from(player);
    snapshot!(g, c = true, y = 4, x = 255, a = g.nz(13 + 34 * player));
    #[cfg(test)]
    {
        g.state.score_x = super::super::state::GameState::panel_origin(player) - 14;
    }
}

/// Snapshot active progress into the current record.
pub(super) fn save_player(g: &mut Game) {
    g.state.save_turn();
    g.cycles += 240;
    #[cfg(test)]
    {
        g.a = g.state.bonus_done;
        g.x = g.state.record + 4;
        g.y = 4;
        g.nz(0);
        g.c = true;
    }
}

/// Split level into layout and difficulty, then reset scheduling, death and random state.
pub(super) fn reset_state(g: &mut Game) {
    let difficulty = g.state.level / super::LAYOUT_COUNT;
    g.state.layout = g.state.level % super::LAYOUT_COUNT;
    g.state.difficulty = difficulty;
    g.state.duck.set_released(difficulty != 0);
    g.state.schedule = super::super::actors::Schedule::new(difficulty);
    g.state.extra_life = Default::default();
    g.state.revive();
    g.state.freeze = 0;
    g.state.rng.reset();
    snapshot!(g, c = difficulty >= 4, x = difficulty, a = g.nz(118));
    g.cycles += 85 + 4 * u64::from(difficulty != 0) + u64::from(difficulty >= 4);
}
