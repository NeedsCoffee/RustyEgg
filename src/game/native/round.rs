use super::super::state::GameState;
use super::Action;
use super::Caption;
use super::Game;
use super::Hen;
use super::Phase::{self, *};
use super::actors::{draw_bird, draw_hen, draw_player};
use super::drawing::{draw_caption, show_player_number};
use super::pixel_position;
use super::players::{init_player, load_player, reset_state, save_player};
use super::requests::{await_host, wait};
use super::select_sprite;
use super::sprite::xor_sprite;
use super::stages::{draw_level, draw_life};
use crate::game::state::SpriteColour;

pub(super) fn announce_player(g: &mut Game) -> Phase {
    draw_caption(
        g,
        #[cfg(test)]
        10682,
        Caption::GetReady,
    );
    draw_caption(
        g,
        #[cfg(test)]
        10689,
        Caption::Player,
    );
    show_player_number(
        g,
        #[cfg(test)]
        10697,
    );
    g.cycles += 33;
    Ready
}

pub(super) fn ready(g: &mut Game) -> Phase {
    wait(g, 20, StartLevel)
}

pub(super) fn start_level(g: &mut Game) -> Phase {
    traced!(10705, reset_state(g));
    traced!(10708, draw_level(g));
    let next = ClearEscape;
    g.pending.spawn = Some(next);
    #[cfg(test)]
    g.trace_call(next);
    g.cycles += 18;
    Spawn
}

pub(super) fn clear_escape(g: &mut Game, phase: Phase) -> Phase {
    snapshot!(g, a = g.nz(124));
    await_host(
        g,
        KeyboardRequest,
        if phase == ClearEscape {
            Input
        } else {
            EnterScore
        },
        8,
    )
}

pub(super) fn next_level(g: &mut Game) -> Phase {
    g.state.level = g.state.level.wrapping_add(1);
    traced!(10804, save_player(g));
    traced!(10807, init_player(g));
    traced!(10810, load_player(g));
    g.cycles += 26;
    StartLevel
}

pub(super) fn begin_death(g: &mut Game) -> Phase {
    traced!(10816, save_player(g));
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
    draw_caption(
        g,
        #[cfg(test)]
        10836,
        Caption::GameOver,
    );
    draw_caption(
        g,
        #[cfg(test)]
        10843,
        Caption::Player,
    );
    show_player_number(
        g,
        #[cfg(test)]
        10851,
    );
    g.cycles += 44;
    wait(g, 10, ClearGameOver)
}

pub(super) fn enter_score(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(ShowRanking);
    g.cycles += 6;
    RankScore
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
    // Inactive slots still consume a turn in the rotation.
    let next = (g.state.player + 1) % GameState::PLAYER_SLOTS;
    g.state.player = next;
    if next >= g.state.player_count {
        g.cycles += 18;
        return NextPlayer;
    }
    if g.state.lives(next) == 0 {
        g.cycles += 26;
        return NextPlayer;
    }
    traced!(10893, load_player(g));
    g.cycles += 34;
    AnnouncePlayer
}

pub(super) fn place_player(g: &mut Game) -> Phase {
    g.state.x = 60;
    g.state.y = 32;
    g.state.set_pose(super::PlayerPose::Right);
    snapshot!(g, a = 6);
    traced!(12090, draw_player(g));
    [g.state.tile_x, g.state.tile_y] = [7, 2];
    [g.state.offset_x, g.state.offset_y] = [7, 0];
    g.state.set_action(Action::Walk);
    g.state.face(super::Facing::Right);
    traced!(12113, draw_life(g));
    let next = g.pending.spawn.take().expect("spawn destination");
    g.transition(next, 59)
}

pub(super) fn spawn(g: &mut Game) -> Phase {
    if g.state.has_lift() {
        g.state.lift.reset();
        g.state.colour = SpriteColour::YELLOW;
        #[cfg(test)]
        let mut calls = [11956, 11971].into_iter();
        for height in g.state.lift.y {
            #[cfg(test)]
            let call = calls.next().unwrap();
            snapshot!(g, a = 5);
            let image = traced!(call, select_sprite(g, 5));
            snapshot!(g, x = g.state.lift.x, y = height);
            let position = traced!(call + 7, pixel_position(g, g.state.lift.x, height));
            traced!(call + 10, xor_sprite(g, position, image));
        }
        g.cycles += 77;
    } else {
        g.cycles += 6;
    }
    g.state.duck.spawn();
    snapshot!(g, a = 0);
    traced!(12000, draw_bird(g));
    let difficulty = g.state.difficulty;
    if difficulty == 1 {
        g.state.hen_count = 0;
    }
    if difficulty >= 3 {
        g.state.hen_count = 5;
    }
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
                pose: Default::default(),
                direction: super::Direction::Right,
                ..hen
            },
        );
        traced!(12067, draw_hen(g, index));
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
