//! Routine-level comparisons isolate edge cases that a complete playthrough rarely visits.

use super::*;
use super::{
    drawing::key_label,
    round::{init_player, load_player, reset_state, save_player},
    scores::{SCORES, find_score, seed_scores, show_scores},
    terrain::tile_index,
};

/// Run a routine from cloned state until the sentinel return and compare reference effects.
fn check_routine<T>(game: &Game, entry: u16, routine: fn(&mut Game) -> T) {
    let mut actual = game.clone();
    let mut expected = game.clone();
    actual.call(0x7ffe);
    expected.call(0x7ffe);
    routine(&mut actual);
    assert_eq!(actual.resume(), 0x7fff);
    let mut address = entry;
    for _ in 0..20000 {
        if address == 0xffee {
            expected.display_byte();
            address = expected.resume();
            continue;
        }
        address = super::super::advance(&mut expected, address);
        if address == 0x7fff {
            if expected != actual {
                let state = |g: &Game| (g.a, g.x, g.y, g.n, g.z, g.c, g.cycles);
                panic!(
                    "routine {entry:04x} expected {:?} got {:?}, ram {:?}",
                    state(&expected),
                    state(&actual),
                    actual
                        .state
                        .iter()
                        .zip(expected.state.iter())
                        .position(|(a, b)| a != b)
                );
            }

            return;
        }
    }
    panic!("routine {entry:04x} did not return");
}

#[test]
fn records_and_difficulty_match_for_every_level() {
    let mut game = Game::boot();
    for player in 0..4 {
        game.state.player = player;
        game.state.record = player << 6;
        for level in 0..=255 {
            game.state.level = level;
            game.state[36 + usize::from(player)] = level;
            game.state[40..48].fill(level);
            game.state[58..62].fill(!level);
            game.state[0x500..0x600].fill(level ^ 85);
            check_routine(&game, 0x2e08, init_player);
            check_routine(&game, 0x2e37, load_player);
            check_routine(&game, 0x2e75, save_player);
            check_routine(&game, 0x2dca, reset_state);
        }
    }
}

#[test]
fn coordinate_edges_and_feedback_match() {
    let mut game = Game::boot();
    for y in 0..=255 {
        game.y = y;
        game.state[102..106].fill(y);
        for x in [0, 1, 19, 20, 127, 159, 254, 255] {
            game.x = x;
            game.c = x & 1 != 0;
            check_routine(&game, 0x1987, |g| {
                pixel_position(g, g.x, g.y);
            });
            check_routine(&game, 0x23ed, |g| {
                tile_index(g, g.x, g.y);
            });
            check_routine(&game, 0x1aa4, random_byte);
        }
    }
}
#[test]
fn player_actions_match_at_tile_boundaries() {
    let mut game = Game::boot();
    game.state[72] = 6;
    game.state[85] = 1;
    game.state[88] = 63;
    game.state[89] = 79;
    game.state[90] = 82;
    for action in 0..=4 {
        for input in 0..32 {
            for offset in 0..8 {
                game.state[96] = input;
                game.state[64..70].copy_from_slice(&[
                    64 + offset,
                    96 + offset,
                    8,
                    12,
                    offset,
                    offset,
                ]);
                game.state.action = action;
                game.state.age = input;
                game.state.drift = if input & 1 == 0 { 1 } else { -1 };
                game.state[91] = if input & 2 == 0 { 0 } else { 255 };
                game.state[1536..2048].fill((input >> 2) & 3);
                let mut actual = game.clone();
                let mut expected = game.clone();
                actual.trace_call(Phase::TestReturn);
                expected.call(0x7ffe);
                assert_eq!(move_player(&mut actual), Phase::TestReturn);
                let mut pc = 0x1e63;
                for _ in 0..20000 {
                    pc = super::super::advance(&mut expected, pc);
                    if pc == 0x7fff {
                        break;
                    }
                }
                assert_eq!(pc, 0x7fff);
                assert!(
                    actual == expected,
                    "action {action}, input {input}, offset {offset}, cycles {} vs {}, RAM {:?}",
                    actual.cycles,
                    expected.cycles,
                    actual
                        .state
                        .iter()
                        .zip(expected.state.iter())
                        .position(|(a, b)| a != b)
                );
            }
        }
    }
}
#[test]
fn score_ties_and_insertions_match() {
    let mut g = Game::boot();
    check_routine(&g, 0x2796, seed_scores);
    seed_scores(&mut g);
    for (i, row) in g.state[SCORES..SCORES + 160]
        .as_chunks_mut::<16>()
        .0
        .iter_mut()
        .enumerate()
    {
        row[6] = 9 - i as u8;
    }
    for points in 0..=10 {
        g.state[40..48].copy_from_slice(&[0, 0, 0, 0, 1, points / 10, points % 10, 0]);
        check_routine(&g, 0x27cb, |g| {
            find_score(g);
        });
    }
    g.state[47] = 1;
    check_routine(&g, 0x27cb, |g| {
        find_score(g);
    });
    check_routine(&g, 0x2838, show_scores);
}

#[test]
fn keyboard_labels_match_for_every_byte() {
    let mut game = Game::boot();
    game.state[119] = 0x80;
    for value in 0..=255 {
        game.x = if value < 2 { value } else { 2 };
        game.state[136] = game.x;
        game.state[0x8000 + usize::from(game.x)] = value;
        check_routine(&game, 0x9dc, |g| key_label(g, g.state.index));
    }
}

#[test]
fn movement_sound_matches_before_mos_submission() {
    let mut game = Game::boot();
    game.state.dx = 1;
    for action in 0..=4 {
        game.state.action = action;
        for age in 0..=255 {
            game.state.age = age;
            let mut expected = game.clone();
            let mut actual = game.clone();
            assert_eq!(movement_sound(&mut actual), Phase::SystemRequest);
            let mut address = 0xc38;
            for _ in 0..16 {
                address = super::super::advance(&mut expected, address);
                if address == 0xfff1 {
                    break;
                }
            }
            assert_eq!(address, 0xfff1);
            expected.restore_continuations();
            expected.request = Request::Sound(Note::from_command(&expected.state[0xc98..0xca0]));
            assert!(
                actual == expected,
                "sound for action {action} at age {age}, native cycles {} reference {}",
                actual.cycles,
                expected.cycles
            );
        }
    }
}

#[test]
fn menu_delay_respects_frame_boundaries() {
    for start in [0u16, 1, 254, 255, 256, 511, 65000, 65534, 65535] {
        for budget in [0, 1, 5, 6, 9, 10, 1275, 1283, 1284, 1285, 60_000, 400_000] {
            let mut game = Game::boot();
            game.trace_call(ScoreWait);
            game.pending.menu = Some(ScoreWait);
            game.menu_ticks = start;
            let mut remaining = start.wrapping_neg();
            let mut cost = 0;
            loop {
                remaining = remaining.wrapping_sub(1);
                cost += if remaining == 0 {
                    14
                } else if remaining.is_multiple_of(256) {
                    9
                } else {
                    5
                };
                if remaining == 0 || cost >= budget {
                    break;
                }
            }
            let phase = advance_delay(&mut game, budget);
            assert_eq!(
                (game.cycles, game.menu_ticks),
                (cost, remaining.wrapping_neg()),
                "start {start} budget {budget}"
            );
            assert_eq!(phase, if remaining == 0 { ScoreWait } else { MenuDelay });
        }
    }
}

#[test]
fn collision_edges_and_wrapped_coordinates_match() {
    let mut game = Game::boot();
    game.state.hen_count = 1;
    game.state.duck.set_released(true);
    for x in [0u8, 72, 255] {
        game.state.x = x;
        for y in [0u8, 1, 4, 5, 128, 255] {
            for dx in [-10i8, -9, -6, -5, 1, 2, 5, 6] {
                let bird_x = x.wrapping_add_signed(dx);
                game.state.duck.x = bird_x;
                game.state.duck.y = y;
                game.state.set_hen(
                    0,
                    Hen {
                        x: bird_x,
                        y,
                        ..Hen::default()
                    },
                );
                for dy in [-20i8, -19, -16, -15, 0, 9, 10, 13, 14, 15] {
                    game.state.y = y.wrapping_add_signed(dy);
                    check_routine(&game, 0x2728, actors::collisions);
                }
            }
        }
    }
}
