//! Recorded inputs and snapshots exercise the host and engine together, including waits between ticks.

use super::*;

#[test]
fn native_assets_match_source() {
    let image = include_bytes!("../../assets/data.bin");
    for (i, layout) in assets::LAYOUTS.iter().enumerate() {
        let entry = 3264 + i * 2;
        let start = usize::from(layout.address);
        assert_eq!(layout.address.to_le_bytes(), image[entry..entry + 2]);
        let bytes = layout.original_bytes();
        assert_eq!(bytes, &image[start..start + bytes.len()]);
    }
    for (i, sprite) in assets::SPRITES.iter().enumerate() {
        let entry = 0x1100 + (i + 1) * 4;
        let start = usize::from(sprite.address);
        assert_eq!(sprite.address.to_le_bytes(), image[entry + 2..entry + 4]);
        assert_eq!(sprite.stride * 8, usize::from(image[entry]));
        assert_eq!(
            sprite.rows.len(),
            sprite.stride * usize::from(image[entry + 1])
        );
        assert_eq!(sprite.rows, &image[start..start + sprite.rows.len()]);
    }
    let game = Game::boot();
    assert_eq!(&game.state[0xc98..0xcb0], &image[0xc98..0xcb0]);
    assert_eq!(assets::DEATH_NOTES.as_flattened(), &image[0x2fb1..0x2fd1]);
    assert_eq!(assets::PALETTE, image[11133..11149]);
}

#[test]
fn compact_blocks_match_original() {
    let mut seed = 0x2943u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 24) as u8
    };
    assert_eq!(BLOCKS.len(), 676);
    for flags in 0..8 {
        let mut state = Game::boot();
        for byte in state.state.iter_mut() {
            *byte = next();
        }
        // Keep indirect addresses and stacked return addresses in range.
        for byte in &mut state.state[..0x300] {
            *byte = (*byte).min(254);
        }
        state.c = flags & 1 != 0;
        state.z = flags & 2 != 0;
        state.n = flags & 4 != 0;
        for &(block, _) in BLOCKS {
            state.a = next();
            state.x = next();
            state.y = next();
            state.sp = next();
            let mut expected = state.clone();
            let mut actual = state.clone();
            let want = original::run(&mut expected, block);
            let got = advance(&mut actual, block);
            let registers = |g: &Game| (g.a, g.x, g.y, g.sp, g.c, g.z, g.n, g.cycles);
            assert_eq!(
                (got, registers(&actual)),
                (want, registers(&expected)),
                "block {block:04x}, flags {flags}"
            );
            assert!(
                actual.state == expected.state,
                "RAM after block {block:04x}, flags {flags}"
            );
        }
    }
}

#[test]
fn replay() {
    check_replay(false);
}
#[test]
fn transitions() {
    check_replay(true);
}
/// Replay captured input and compare the chosen gameplay or transition records.
#[cfg(test)]
fn check_replay(transitions: bool) {
    let data = std::fs::read(if transitions {
        "tests/fixtures/transitions.bin"
    } else {
        "tests/fixtures/game.bin"
    })
    .unwrap();
    let mut g = Game::boot();
    g.transitions = transitions;
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    assert_eq!(g.ticks, 1, "{:?}", g.phase);
    let count = if transitions { 35 } else { 356 };
    assert_eq!(data.len(), count * 21584);
    let times: Vec<_> = include_str!("../fixtures/audio.csv")
        .lines()
        .filter(|l| l.starts_with("tick,"))
        .map(|l| l.split(",").nth(2).unwrap().parse::<u64>().unwrap())
        .collect();
    let mut elapsed_ms = 0u64;
    for (i, f) in data.as_chunks::<21584>().0.iter().enumerate() {
        if !transitions {
            let diff = (elapsed_ms * 500).abs_diff(times[i]);
            assert!(
                diff <= 1500,
                "tick {i} timed at {elapsed_ms} ms, error {diff} samples"
            );
        }
        let actual = [
            &g.state[32..112],
            &g.state[1024..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        let diff: Vec<_> = actual
            .iter()
            .zip(f)
            .enumerate()
            .filter(|(j, (a, b))| (*j < 120 || *j >= 592) && a != b)
            .take(12)
            .collect();
        assert!(diff.is_empty(), "tick {i} {diff:?}");
        let key = match i + 1 {
            0..35 => 1,
            35..55 => 17,
            55..90 => 2,
            90..150 => 10,
            150..240 => 1,
            _ => 10,
        };
        if i + 1 < count {
            g.keys.clear();
            for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
                if !transitions && key & (1 << j) != 0 {
                    g.keys.push(k);
                }
            }
            for _ in 0..500 {
                g.step();
                elapsed_ms += u64::from(g.step_ms);

                if g.ticks == i + 2 {
                    break;
                }
            }
            assert_eq!(g.ticks, i + 2);
        }
    }
    if transitions {
        return;
    }
    assert_eq!(
        g.sounds
            .iter()
            .flat_map(|event| event.note.command())
            .collect::<Vec<_>>(),
        include_bytes!("../fixtures/sounds.bin").as_slice()
    );
}

#[test]
fn high_score_entry() {
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    g.keys.clear();
    g.state[0x20] = 1;
    g.state[0x28] = 9;
    g.state[0x4f] = 1;
    for _ in 0..500 {
        g.step();
        if g.entering_name() {
            break;
        }
    }
    assert!(g.entering_name());
    let before = g.state[0x3000..0x8000].to_vec();
    g.echo_name("RUSTY");
    assert!(g.state[0x3000..0x8000] != before);
    g.name = Some("RUSTY".into());
    g.step();
    assert_eq!(&g.state[0x438..0x440], b"RUSTY   ");
}

#[test]
fn four_player_rotation() {
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x12] };
        g.step();
        if g.ticks != 0 {
            break;
        }
    }
    assert_eq!(g.state[0x5e], 4);
    g.keys.clear();
    for player in 0..4 {
        assert_eq!(g.state[0x5d], player);
        g.state[0x4f] = 1;
        let tick = g.ticks;
        for _ in 0..500 {
            g.step();
            if g.ticks > tick {
                break;
            }
        }
        assert_eq!(g.ticks, tick + 1);
    }
    assert_eq!(g.state[0x5d], 0);
    assert_eq!(&g.state[0x20..0x24], &[4; 4]);
}

#[test]
fn pause_and_abort_return_to_attract_mode() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
        game.step();
        if game.ticks != 0 {
            break;
        }
    }
    assert_eq!(game.ticks, 1);
    let screen = game.state.screen;
    game.keys = vec![0x54]; // Hold
    for _ in 0..4 {
        game.step();
        assert_eq!(game.ticks, 1);
        assert!(game.state.screen == screen);
    }
    game.keys.push(0x70); // Escape
    for _ in 0..100 {
        game.step();
        if game.phase == MenuDelay {
            break;
        }
    }
    assert_eq!(game.phase, MenuDelay);
    assert_eq!(game.ticks, 1);
}

#[test]
fn desktop_wasd_remapping() {
    let mut g = Game::desktop();
    for _ in 0..20 {
        g.step();
        if g.phase == MenuDelay {
            break;
        }
    }
    g.keys = vec![0x46];
    for _ in 0..20 {
        g.step();
        if g.phase == Redefine || g.state[0x28] == 0x54 {
            break;
        }
    }
    g.keys.clear();
    for _ in 0..32 {
        g.step();
    }
    // Up, Down, duplicate Down, reserved Hold, Left, Right, Jump.
    for (code, count) in [
        (0x21, 1),
        (0x51, 2),
        (0x51, 2),
        (0x54, 2),
        (0x41, 3),
        (0x32, 4),
        (0x62, 5),
    ] {
        g.keys = vec![code];
        g.step();
        g.keys.clear();
        g.step();
        assert_eq!(g.state[0x60], count, "after key {code:x}");
        if count < 5 {
            assert!(g.take_completed_keys().is_none());
        }
    }
    let bindings = g.take_completed_keys().unwrap();
    assert_eq!(bindings, [0x32, 0x41, 0x51, 0x21, 0x62]);
    assert!(g.take_completed_keys().is_none());
    let mut g = Game::desktop();
    g.restore_keys_on_boot(bindings);
    g.step();
    // MOS INKEY stores complemented key numbers.
    assert_eq!(&g.state[0x61..0x66], &[!0x32, !0x41, !0x51, !0x21, !0x62]);
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks > 0 {
            break;
        }
    }
    assert_eq!(g.ticks, 1);
    g.keys = vec![0x51];
    g.step();
    assert_eq!(g.state[0x60], 4, "S must set Down during gameplay");
}

#[test]
fn redefine_keys() {
    for held in [false, true] {
        let mut g = Game::boot();
        for _ in 0..20 {
            g.step();
            if g.phase == MenuDelay {
                break;
            }
        }
        g.keys = vec![0x46];
        for _ in 0..20 {
            g.step();
            if g.phase == Redefine || g.state[0x28] == 0x54 {
                break;
            }
        }
        if !held {
            g.keys.clear();
        }
        for _ in 0..32 {
            g.step();
        }
        g.keys.clear();
        let (capture, keys): (&[u8], &[u8]) = if held {
            (
                include_bytes!("../fixtures/held-keys.bin"),
                &[0x21, 0x51, 0x41, 0x32, 0x62, 0x49],
            )
        } else {
            (
                include_bytes!("../fixtures/tap-keys.bin"),
                &[0x10, 0x41, 0x36, 0x37, 0x62],
            )
        };
        assert_eq!(&g.state[0x60..0x66], &capture[..6]);
        for (index, &code) in keys.iter().enumerate() {
            g.keys = vec![code];
            g.step();
            g.keys.clear();
            g.step();
            assert_eq!(
                &g.state[0x60..0x66],
                &capture[(index + 1) * 6..(index + 2) * 6],
                "key {code:x} after held={held}"
            );
        }
    }
}

#[test]
fn natural_level_progression() {
    let input = std::fs::read("tests/fixtures/route.bin").unwrap();
    let trace = std::fs::read("tests/fixtures/route-reference.bin").unwrap();
    let mut diffs = trace.as_chunks::<3>().0.iter();
    let mut frame = vec![0u8; 21112];
    let mut g = Game::boot();
    for i in 0..500 {
        g.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        g.step();
        if g.ticks > 0 {
            break;
        }
    }
    let mut compared = 0;
    let mut native_ms = 0u64;
    let mut timeline = Vec::new();
    let oracle: Vec<u64> = std::fs::read_to_string("tests/fixtures/route-cycles.csv")
        .unwrap()
        .lines()
        .map(|v| v.parse().unwrap())
        .collect();
    for i in 0..=input.len() {
        let Some(first) = diffs.next() else { break };
        for change in std::iter::once(first).chain(diffs.by_ref()) {
            let index = u16::from_le_bytes([change[0], change[1]]);
            if index == 65535 {
                break;
            }
            frame[index as usize] = change[2];
        }
        let actual = [
            &g.state[32..112],
            &g.state[1024..1064],
            &g.state[1536..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        if let Some(j) = actual.iter().zip(&frame).position(|(a, b)| a != b) {
            panic!(
                "tick {i}, level {} byte {j} expected {} got {}",
                g.state[80], frame[j], actual[j]
            );
        }
        timeline.push((
            native_ms,
            oracle[i],
            g.state[80],
            g.state[32],
            g.sounds.len(),
        ));
        compared += 1;
        if i == input.len() {
            break;
        }
        g.keys.clear();
        for (j, k) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if input[i] & (1 << j) != 0 {
                g.keys.push(k);
            }
        }
        for _ in 0..500 {
            g.step();
            native_ms += u64::from(g.step_ms);
            if g.ticks == i + 2 {
                break;
            }
        }
        assert_eq!(g.ticks, i + 2);
    }
    println!(
        "Compared {compared} frames, reached level {}",
        g.state[80] + 1
    );
    assert_eq!(compared, input.len() + 1);
    assert_eq!(compared, oracle.len());
    let max_us = timeline
        .iter()
        .map(|&(ms, cycles, ..)| (ms * 2000).abs_diff(cycles) / 2)
        .max()
        .unwrap();
    println!("Full route maximum drift {max_us} microseconds");
    assert!(max_us < 20000, "drift exceeded one 50 Hz refresh");
    if std::env::var_os("RUSTYEGG_REPORT").is_some() {
        let data = timeline
            .iter()
            .map(|(ms, cycles, level, lives, sounds)| {
                format!("{ms},{cycles},{level},{lives},{sounds}\n")
            })
            .collect::<String>();
        std::fs::write("route-timing.csv", data).unwrap();
    }
    let expected = std::fs::read("tests/fixtures/route-sounds.bin").unwrap();
    let notes = g
        .sounds
        .iter()
        .flat_map(|event| event.note.command())
        .collect::<Vec<_>>();
    assert_eq!(notes.len(), expected.len());
    for (j, (n, e)) in notes.iter().zip(expected).enumerate() {
        assert_eq!(*n, e, "sound byte {j}");
    }
    assert_eq!(g.state[80], 8);
    assert_eq!(g.state[32], 9);
    assert_eq!(notes.len(), 6107 * 8);
}

#[test]
fn shortcuts_block_scores_until_the_next_game() {
    for key in [0x76, 0x77] {
        let mut game = Game::desktop();
        for assisted in [true, false] {
            for i in 0..500 {
                game.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
                game.step();
                if game.phase == Input {
                    break;
                }
            }
            assert_eq!(game.phase, Input);
            let rankings = game.state.rankings;
            if assisted {
                game.keys = vec![0, key];
                game.step();
                game.keys.clear();
                for _ in 0..100 {
                    if game.phase == Input {
                        break;
                    }
                    game.step();
                }
            }
            assert_eq!(game.phase, Input);
            game.keys.clear();
            game.state.lives[0] = 1;
            game.state.score.digits[3] = 9;
            game.state.dead = 1;
            for _ in 0..500 {
                game.step();
                if game.entering_name() || game.phase == MenuDelay {
                    break;
                }
            }
            assert_eq!(game.entering_name(), !assisted, "key {key:#x}");
            if assisted {
                assert_eq!(game.phase, MenuDelay);
                assert_eq!(game.state.rankings, rankings);
                assert!(game.take_completed_scores().is_none());
            }
        }
    }
}

#[test]
fn add_one_life_per_press() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    assert_eq!(game.phase, Input);
    let mut expected = game.state.lives;
    let score = game.state.score;
    game.keys = vec![0x77];
    game.step();
    assert_eq!(game.state.lives, expected);
    for _ in 0..2 {
        game.keys = vec![0, 0x77];
        game.step();
        expected[0] += 1;
        assert_eq!(game.state.lives, expected);
        game.step();
        assert_eq!(game.state.lives, expected);
        assert_eq!(game.state.score, score);
        game.keys = vec![0];
        game.step();
    }
}

#[test]
fn skip_level_once_per_press() {
    let mut game = Game::desktop();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    assert_eq!(game.phase, Input);
    let lives = game.state.lives;
    let score = game.state.score;
    game.keys = vec![0x76];
    game.step();
    assert_eq!(game.state.level, 0);
    for level in 1..=2 {
        game.keys = vec![0, 0x76];
        for _ in 0..100 {
            game.step();
            if game.phase == Input {
                break;
            }
        }
        assert_eq!(game.phase, Input);
        game.step();
        assert_eq!(game.state.level, level);
        assert_eq!(game.state.lives, lives);
        assert_eq!(game.state.score, score);
        game.keys = vec![0];
        game.step();
    }
}

#[test]
fn bonus_cadence() {
    let mut game = Game::boot();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks > 0 {
            break;
        }
    }
    game.keys.clear();
    for level in 0..8 {
        game.state[0x39] = 0;
        game.step();
        assert_eq!(game.phase, StartBonus);
        let mut bonus = 0u64;

        for _ in 0..300 {
            game.step();
            bonus += u64::from(game.step_ms);
            if game.phase == NextLevel {
                break;
            }
        }

        let mut redraw = 0u64;
        for _ in 0..100 {
            game.step();
            redraw += u64::from(game.step_ms);
            if game.phase == Input {
                break;
            }
        }
        assert_eq!(game.state[0x50], level + 1);
        let time = |address: &str| -> u64 {
            include_str!("../fixtures/bonus.csv")
                .lines()
                .find_map(|row| {
                    let mut cells = row.split(',');
                    if cells.next()?.parse::<u8>().ok()? == level + 1 && cells.next()? == address {
                        cells.next()?.parse().ok()
                    } else {
                        None
                    }
                })
                .unwrap()
        };
        let bonus_end = time("2a30");
        assert!(
            (bonus * 2000).abs_diff(bonus_end - time("2a0a")) <= 4000,
            "level {level} bonus duration"
        );
        assert!(
            (redraw * 2000).abs_diff(time("29dd") - bonus_end) <= 6000,
            "level {level} redraw duration"
        );
    }
}
#[test]
fn later_rounds_and_wrap() {
    let reference = std::fs::read("tests/fixtures/late.bin").unwrap();
    let mut g = Game::boot();
    g.late = Some((0, 0));
    let frames = reference.as_chunks::<21112>().0;
    for (i, expected) in frames.iter().enumerate() {
        for j in 0..500 {
            g.keys = if i == 0 {
                if j < 20 { vec![0x51] } else { vec![0x12] }
            } else {
                vec![]
            };
            g.step();
            if g.ticks > i {
                break;
            }
        }
        assert_eq!(g.ticks, i + 1);
        let actual = [
            &g.state[32..112],
            &g.state[1024..1064],
            &g.state[1536..2048],
            &g.state[0x3000..0x8000],
        ]
        .concat();
        if let Some(offset) = actual.iter().zip(expected).position(|(a, b)| a != b) {
            panic!(
                "tick {i} byte {offset} expected {} got {}",
                expected[offset], actual[offset]
            );
        }
    }
    assert_eq!(g.late.unwrap().0, 6);
    assert_eq!(g.state[0x50], 0);
}

#[test]
#[ignore = "times simulation only, excluding audio synthesis and presentation"]
fn compare_route_engines() {
    use std::time::{Duration, Instant};

    let mut reference = Game::boot();
    let mut native = Game::boot();
    let mut elapsed = [Duration::ZERO; 2];
    let mut steps = 0;
    let mut compare = |game: &mut Game| {
        reference.keys.clone_from(&game.keys);
        let start = Instant::now();
        reference.step_inner::<true>();
        elapsed[0] += start.elapsed();
        let start = Instant::now();
        game.step_inner::<false>();
        elapsed[1] += start.elapsed();
        steps += 1;
        assert!(*game == reference, "divergence at step {steps}");
    };
    for i in 0..500 {
        native.keys = vec![if i < 20 { 0x51 } else { 0x30 }];
        compare(&mut native);
        if native.ticks != 0 {
            break;
        }
    }
    let route = std::fs::read("tests/fixtures/route.bin").unwrap();
    for (i, mask) in route.iter().enumerate() {
        native.keys.clear();
        for (j, key) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
            if mask & (1 << j) != 0 {
                native.keys.push(key);
            }
        }
        for _ in 0..500 {
            compare(&mut native);
            if native.ticks == i + 2 {
                break;
            }
        }
        assert_eq!(native.ticks, i + 2);
    }
    println!(
        "{steps} matching steps, {} ticks, interpreter {:?}, native {:?}",
        native.ticks, elapsed[0], elapsed[1]
    );
}
