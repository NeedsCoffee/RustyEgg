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
use super::players::{init_player, load_player, reset_state, save_player};
use super::requests::{await_host, wait};
use super::stages::{draw_level, draw_life};
#[cfg(test)]
use super::trace_sites as sites;
use crate::game::state::SpriteColour;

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

pub(super) fn ready(g: &mut Game) -> Phase {
    wait(g, 20, StartLevel)
}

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

pub(super) fn clear_escape(g: &mut Game, next: Phase) -> Phase {
    snapshot!(g, a = g.nz(124));
    await_host(g, super::Request::KeyboardBarrier, next, 8)
}

pub(super) fn next_level(g: &mut Game) -> Phase {
    g.state.level = g.state.level_number();
    traced!(sites::NEXT_LEVEL_TO_SAVE_PLAYER, save_player(g));
    traced!(sites::NEXT_LEVEL_TO_INIT_PLAYER, init_player(g));
    traced!(sites::NEXT_LEVEL_TO_LOAD_PLAYER, load_player(g));
    g.cycles += 26;
    StartLevel
}

pub(super) fn begin_death(g: &mut Game) -> Phase {
    traced!(sites::BEGIN_DEATH_TO_SAVE_PLAYER, save_player(g));
    snapshot!(g, x = 176, y = 47);
    #[cfg(test)]
    g.trace_call(LoseLife);
    g.cycles += 16;
    DeathSound
}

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

pub(super) fn show_ranking(g: &mut Game) -> Phase {
    wait(g, 5, RetirePlayer)
}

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
                pose: super::super::hen::HenPose::default(),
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
