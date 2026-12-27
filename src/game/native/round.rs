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

pub(super) fn run_round(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        AnnouncePlayer => {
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
        Ready => wait(g, 20, StartLevel),
        StartLevel => {
            traced!(10705, reset_state(g));
            traced!(10708, draw_level(g));
            let next = ClearEscape;
            g.pending.spawn = Some(next);
            #[cfg(test)]
            g.trace_call(next);
            g.cycles += 18;
            Spawn
        }
        ClearEscape | ClearGameOver => {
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
        NextLevel => {
            g.state.level = g.state.level.wrapping_add(1);
            traced!(10804, save_player(g));
            traced!(10807, init_player(g));
            traced!(10810, load_player(g));
            g.cycles += 26;
            StartLevel
        }
        Death => {
            traced!(10816, save_player(g));
            snapshot!(g, x = 176, y = 47);
            #[cfg(test)]
            g.trace_call(LoseLife);
            g.cycles += 16;
            DeathSound
        }
        LoseLife => {
            let lives = usize::from(g.state.player);
            g.state.lives[lives] = g.state.lives[lives].wrapping_sub(1);
            if g.state.lives[lives] != 0 {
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
        EnterScore => {
            #[cfg(test)]
            g.trace_call(ShowRanking);
            g.cycles += 6;
            RankScore
        }
        ShowRanking => wait(g, 5, RetirePlayer),
        RetirePlayer => {
            g.state.active_players -= 1;
            if g.state.active_players == 0 {
                g.cycles += 11;
                Attract
            } else {
                g.cycles += 7;
                NextPlayer
            }
        }
        NextPlayer => {
            let next = (g.state.player + 1) & 3;
            g.state.player = next;
            if next >= g.state.player_count {
                g.cycles += 18;
                return NextPlayer;
            }
            if g.state.lives[usize::from(next)] == 0 {
                g.cycles += 26;
                return NextPlayer;
            }
            traced!(10893, load_player(g));
            g.cycles += 34;
            AnnouncePlayer
        }
        PlacePlayer => {
            g.state.x = 60;
            g.state.y = 32;
            g.state.sprite = 6;
            snapshot!(g, a = 6);
            traced!(12090, draw_player(g));
            [g.state.tile_x, g.state.tile_y] = [7, 2];
            [g.state.offset_x, g.state.offset_y] = [7, 0];
            g.state.set_action(Action::Walk);
            g.state.facing = 1;
            traced!(12113, draw_life(g));
            let next = g.pending.spawn.take().expect("spawn destination");
            g.transition(next, 59)
        }
        _ => unreachable!(),
    }
}

pub(super) fn spawn(g: &mut Game) -> Phase {
    if g.state.lifts != 0 {
        g.state.lift_y = [8, 90];
        g.state.second_lift = Default::default();
        g.state.colour = 2;
        #[cfg(test)]
        let mut calls = [11956, 11971].into_iter();
        for height in [8, 90] {
            #[cfg(test)]
            let call = calls.next().unwrap();
            snapshot!(g, a = 5);
            let image = traced!(call, select_sprite(g, 5));
            snapshot!(g, x = g.state.lift_x, y = height);
            let position = traced!(call + 7, pixel_position(g, g.state.lift_x, height));
            traced!(call + 10, xor_sprite(g, position, image));
        }
        g.cycles += 77;
    } else {
        g.cycles += 6;
    }
    [g.state.duck_x, g.state.duck_y] = [4, 204];
    g.state.duck_dx = 0;
    g.state.duck_dy = 0;
    g.state.duck_pose = 0;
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
                x: hen.col << 3,
                y: (hen.row << 3).wrapping_add(20),
                step: 0,
                pose: 0,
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
