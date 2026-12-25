//! Native routines. Timing charges include the original taken branches and page crossings.
//! Calls mirror return bytes in RAM for exact snapshots. Rust controls synchronous returns.

use super::Game;
include!("movement.rs");
include!("controls.rs");
include!("sprite.rs");
include!("players.rs");
include!("drawing.rs");
include!("actors.rs");
include!("scores.rs");
include!("stages.rs");

// BBC Mode 2 interleaves eight scan lines per character row.
fn screen_address(g: &mut Game) {
    g.cycles += 152;
    g.y = !g.y;
    let column = u16::from(g.x / 2) * 8;
    let address = 0x3000 + u16::from(g.y / 8) * 640 + u16::from(g.y % 8) + column;
    [g.m[112], g.m[113]] = address.to_le_bytes();
    g.m[114] = g.y % 8;
    g.m[115] = g.x % 2;
    g.m[116] = (column >> 8) as u8;
    g.c = false;
    g.a = g.nz(g.m[113]);
}
fn sprite_descriptor(g: &mut Game) {
    g.cycles += 91;
    let index = 0x1100 + usize::from(g.a) * 4;
    let width = g.m[index];
    g.m[121] = width;
    let rounded = width.wrapping_add(7);
    g.c = rounded & 4 != 0;
    g.m[122] = rounded >> 3;
    g.m[120] = g.m[index + 1];
    g.x = g.m[index + 2];
    g.y = 3;
    g.a = g.nz(g.m[index + 3]);
    g.m[118] = g.x;
    g.m[119] = g.a;
}
// Host-visible stops include audio queue stalls, player input, timer waits
// and the two bonus-countdown presentation boundaries.
pub(super) fn run(g: &mut Game, phase: u16) -> u16 {
    match phase {
        0x900..=0xbef | 0x1a3b..=0x1a97 => run_controls(g, phase),
        0xc38 => movement_sound(g),
        0xc97 | 0x1b32 | 0x293e | 0x2cd7 => finish(g, 6),
        0x1b10 => {
            g.a = 3;
            g.x = 0;
            g.y = g.nz(0);
            suspend(g, 0xfff1, 0x1b19, 12)
        }
        0x1b19 => {
            if g.m[1] == 0 {
                g.c = g.m[0] >= 3;
                if !g.c {
                    g.cycles += 13;
                    return 0x1b10;
                }
                g.cycles += 12;
            } else {
                g.cycles += 6;
            }
            g.m[0..2].fill(0);
            g.a = 4;
            g.x = 0;
            g.y = g.nz(0);
            suspend(g, 0xfff1, 0x1b32, 20)
        }
        0x1e63 => move_player(g),
        0x221f | 0x2256 => collect(g, phase == 0x2256),
        0x28be..=0x2930 => score_entry(g, phase),
        0x29ab => suspend(g, 0x2ad7, 0x29ae, 6),
        0x29ae => suspend(g, 0x2c6f, 0x29b1, 6),
        0x29b1 => suspend(g, 0x2b8d, 0x29b4, 6),
        0x29b4 => {
            text_at(g, 10682, 0x2ab2);
            text_at(g, 10689, 0x2ac9);
            show_player_number(g, 10697);
            g.cycles += 33;
            0x29ca
        }
        0x29ca => wait(g, 20, 0x29cf),
        0x29cf => {
            g.invoke(10705, reset_state);
            g.invoke(10708, draw_level);
            suspend(g, 0x2e9c, 0x29d8, 18)
        }
        0x29d8 | 0x2a69 => {
            g.a = g.nz(124);
            suspend(g, 0xfff4, phase + 5, 8)
        }
        0x29dd => suspend(g, 0x1a3b, 0x29e0, 6),
        0x29e0 => suspend(g, 0x1e63, 0x29e3, 6),
        0x29e3 => suspend(g, 0xc38, 0x29e6, 6),
        0x29e6 => {
            g.invoke(10728, animate_lift);
            g.invoke(10731, update_birds);
            g.invoke(10734, award_life);
            g.invoke(10737, collisions);
            suspend(g, 0x1b10, 0x29f5, 30)
        }
        0x29f5 => {
            if g.m[79] != 0 {
                g.cycles += 7;
                return 0x2a3e;
            }
            g.c = g.m[65] >= 17;
            if !g.c {
                g.cycles += 14;
                return 0x2a3e;
            }
            g.cycles += 12;
            0x29ff
        }
        0x29ff => {
            g.a = g.nz(g.m[57]);
            if g.a == 0 {
                g.cycles += 6;
                return 0x2a0a;
            }
            g.a = g.nz(g.m[96]);
            if g.a >= 128 {
                g.cycles += 12;
                0x29ae
            } else {
                g.cycles += 13;
                0x29dd
            }
        }
        0x2a0a | 0x2a2c => {
            g.a = g.nz(g.m[61]);
            g.cycles += 5 + u64::from((g.a == 0) == (phase == 0x2a2c));
            if g.a == 0 { 0x2a0e } else { 0x2a30 }
        }
        0x2a0e => {
            g.a = 1;
            g.x = 6;
            g.invoke(10772, add_score);
            g.invoke(10775, decrement_bonus);
            g.invoke(10778, award_life);
            g.cycles += 27;
            g.a = g.nz(g.m[60]);
            if g.a == 0 {
                g.cycles += 1;
            } else {
                g.c = g.a >= 5;
                g.nz(g.a.wrapping_sub(5));
                g.cycles += 4;
                if g.a != 5 {
                    g.cycles += 1;
                    return 0x2a2c;
                }
            }
            sound(g, 176, 0x2a2c)
        }
        0x2a30 => {
            g.m[LEVEL] = g.m[LEVEL].wrapping_add(1);
            g.invoke(10804, save_player);
            g.invoke(10807, init_player);
            g.invoke(10810, load_player);
            g.cycles += 26;
            0x29cf
        }
        0x2a3e => {
            g.invoke(10816, save_player);
            g.x = 176;
            g.y = 47;
            suspend(g, 0x2f86, 0x2a48, 16)
        }
        0x2a48 => {
            let lives = 32 + usize::from(g.m[PLAYER]);
            g.m[lives] = g.m[lives].wrapping_sub(1);
            if g.m[lives] != 0 {
                g.cycles += 12;
                return 0x2a7a;
            }
            text_at(g, 10836, 0x2a94);
            text_at(g, 10843, 0x2ac9);
            show_player_number(g, 10851);
            g.cycles += 44;
            wait(g, 10, 0x2a69)
        }
        0x2a6e => suspend(g, 0x28be, 0x2a71, 6),
        0x2a71 => wait(g, 5, 0x2a76),
        0x2a76 => {
            g.m[95] -= 1;
            if g.m[95] == 0 {
                g.cycles += 11;
                0x29ae
            } else {
                g.cycles += 7;
                0x2a7a
            }
        }
        0x2a7a => {
            let next = (g.m[PLAYER] + 1) & 3;
            g.m[PLAYER] = next;
            if next >= g.m[94] {
                g.cycles += 18;
                return 0x2a7a;
            }
            if g.m[32 + usize::from(next)] == 0 {
                g.cycles += 26;
                return 0x2a7a;
            }
            g.invoke(10893, load_player);
            g.cycles += 34;
            0x29b4
        }
        0x2ad7..=0x2db7 => menu(g, phase),
        0x2e9c => spawn(g),
        0x2f2c => {
            g.m[64] = 60;
            g.m[65] = 32;
            g.m[72] = 6;
            g.a = 6;
            g.invoke(12090, draw_player);
            g.m[66..70].copy_from_slice(&[7, 2, 7, 0]);
            g.m[73] = 0;
            g.m[76] = 1;
            g.invoke(12113, draw_life);
            finish(g, 59)
        }
        0x2f86 | 0x2fab => {
            if phase == 0x2f86 {
                g.m[118] = g.x;
                g.m[119] = g.y;
                g.m[137] = 0;
                g.m[138] = g.m[g.ptr(118)];
                g.cycles += 19;
            } else {
                g.m[138] -= 1;
                if g.m[138] == 0 {
                    g.nz(0);
                    return finish(g, 13);
                }
                g.cycles += 8;
            }
            for field in [3236, 3238] {
                g.m[137] += 1;
                let base = g.ptr(118);
                let pos = base + usize::from(g.m[137]);
                g.m[field] = g.m[pos];
                g.cycles += u64::from((base ^ pos) >= 256);
            }
            g.cycles += 28;
            sound(g, 160, 0x2fab)
        }
        _ => unreachable!(),
    }
}

fn show_player_number(g: &mut Game, call: u16) {
    g.a = g.nz(g.m[PLAYER] + 49);
    g.c = false;
    g.invoke(call, Game::display_byte);
}

fn score_entry(g: &mut Game, phase: u16) -> u16 {
    match phase {
        0x28be => {
            g.invoke(10432, find_score);
            let rank = g.m[138];
            if rank == 11 {
                return finish(g, 19);
            }
            g.m[136] = rank;
            let y = 704 - 48 * u16::from(rank - 1);
            g.m[10598..10600].copy_from_slice(&y.to_le_bytes());
            text_at(g, 10486, 0x2969);
            show_player_number(g, 10494);
            g.invoke(10497, show_scores);
            text_at(g, 10504, 0x295e);
            g.cycles += 14
                + 24
                + if rank == 1 {
                    1
                } else {
                    1 + 27 * u64::from(rank - 1)
                }
                + 10
                + 13
                + 6
                + 10;
            g.a = 4;
            g.x = g.nz(1);
            suspend(g, 0xfff4, 0x2910, 10)
        }
        0x2910 => {
            g.a = 15;
            g.x = g.nz(1);
            suspend(g, 0xfff4, 0x2917, 10)
        }
        0x2917 => {
            g.a = 229;
            g.x = 1;
            g.y = g.nz(0);
            suspend(g, 0xfff4, 0x2920, 12)
        }
        0x2920 => {
            g.x = 157;
            g.y = 41;
            g.a = g.nz(0);
            suspend(g, 0xfff1, 0x2929, 12)
        }
        0x2929 => {
            g.x = g.m[136];
            g.invoke(10541, score_address);
            g.cycles += 11;
            for i in 8..16 {
                g.y = i;
                g.a = g.m[10650 + usize::from(i)];
                g.cycles += 8;
                if g.a == 13 {
                    g.c = true;
                    g.nz(0);
                    g.cycles += 1;
                    return 0x293e;
                }
                g.m[g.ptr(118) + usize::from(i)] = g.a;
                g.cycles += 12 + u64::from(i != 15);
            }
            g.y = 16;
            g.c = true;
            g.nz(0);
            0x293e
        }
        _ => unreachable!(),
    }
}

include!("menu.rs");
#[cfg(test)]
mod tests {
    use super::*;

    fn check_routine(game: &Game, entry: u16, routine: fn(&mut Game)) {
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
                            .m
                            .iter()
                            .zip(expected.m.iter())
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
            game.m[PLAYER] = player;
            game.m[RECORD] = player << 6;
            for level in 0..=255 {
                game.m[LEVEL] = level;
                game.m[36 + usize::from(player)] = level;
                game.m[40..48].fill(level);
                game.m[58..62].fill(!level);
                game.m[PLAYERS..PLAYERS + 256].fill(level ^ 85);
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
            game.m[102..106].fill(y);
            for x in [0, 1, 19, 20, 127, 159, 254, 255] {
                game.x = x;
                game.c = x & 1 != 0;
                check_routine(&game, 0x1987, screen_address);
                check_routine(&game, 0x23ed, tile_index);
                check_routine(&game, 0x1aa4, random_byte);
            }
        }
    }
    #[test]
    fn player_actions_match_at_tile_boundaries() {
        let mut game = Game::boot();
        game.m[72] = 6;
        game.m[85] = 1;
        game.m[88] = 63;
        game.m[89] = 79;
        game.m[90] = 82;
        for action in WALK..=RIDE {
            for input in 0..32 {
                for offset in 0..8 {
                    game.m[96] = input;
                    game.m[64..70].copy_from_slice(&[
                        64 + offset,
                        96 + offset,
                        8,
                        12,
                        offset,
                        offset,
                    ]);
                    game.m[ACTION] = action;
                    game.m[AGE] = input;
                    game.m[DRIFT] = if input & 1 == 0 { 1 } else { 255 };
                    game.m[91] = if input & 2 == 0 { 0 } else { 255 };
                    game.m[1536..2048].fill((input >> 2) & 3);
                    let mut actual = game.clone();
                    let mut expected = game.clone();
                    actual.call(0x7ffe);
                    expected.call(0x7ffe);
                    assert_eq!(move_player(&mut actual), 0x7fff);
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
                            .m
                            .iter()
                            .zip(expected.m.iter())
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
        for (i, row) in g.m[SCORES..SCORES + 160]
            .as_chunks_mut::<16>()
            .0
            .iter_mut()
            .enumerate()
        {
            row[6] = 9 - i as u8;
        }
        for points in 0..=10 {
            g.m[40..48].copy_from_slice(&[0, 0, 0, 0, 1, points / 10, points % 10, 0]);
            check_routine(&g, 0x27cb, find_score);
        }
        g.m[47] = 1;
        check_routine(&g, 0x27cb, find_score);
        check_routine(&g, 0x2838, show_scores);
    }

    #[test]
    fn keyboard_labels_match_for_every_byte() {
        let mut game = Game::boot();
        game.m[119] = 0x80;
        for value in 0..=255 {
            game.x = if value < 2 { value } else { 2 };
            game.m[136] = game.x;
            game.m[0x8000 + usize::from(game.x)] = value;
            check_routine(&game, 0x9dc, key_label);
        }
    }

    #[test]
    fn movement_sound_matches_before_mos_submission() {
        let mut game = Game::boot();
        game.m[DX] = 1;
        for action in WALK..=RIDE {
            game.m[ACTION] = action;
            for age in 0..=255 {
                game.m[AGE] = age;
                let mut expected = game.clone();
                let mut actual = game.clone();
                assert_eq!(movement_sound(&mut actual), 0xfff1);
                let mut address = 0xc38;
                for _ in 0..16 {
                    address = super::super::advance(&mut expected, address);
                    if address == 0xfff1 {
                        break;
                    }
                }
                assert_eq!(address, 0xfff1);
                assert!(
                    actual == expected,
                    "sound for action {action} at age {age}, native cycles {} reference {}",
                    actual.cycles,
                    expected.cycles
                );
            }
        }
    }
}
