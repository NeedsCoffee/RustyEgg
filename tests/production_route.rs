//! Exercise the public library without the unit-test RAM representation or interpreter.

use rustyegg::game::Game;
// Integration tests use the production layout. The reference fingerprint
// comes from the pre-conversion engine, including waits between game ticks.
/// Fold bytes into the existing route fingerprint in observation order.
fn record(hash: &mut u64, bytes: &[u8]) {
    for &byte in bytes {
        *hash = (*hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
}

#[test]
fn production_route() {
    let mut hash = 0xcbf29ce484222325u64;
    let mut g = Game::boot();
    let route = std::fs::read("tests/fixtures/route.bin").unwrap();
    for step in 0..11862usize {
        if g.ticks == 0 {
            g.keys = if step < 20 { vec![0x51] } else { vec![0x30] };
        } else {
            let mask = route[g.ticks - 1];
            set_controls(&mut g, mask);
        }
        let before = g.sounds.len();
        g.step();
        record(&mut hash, &(g.ticks as u32).to_le_bytes());
        record(&mut hash, &g.step_ms.to_le_bytes());
        record(&mut hash, &(g.sounds[before..].len() as u32).to_le_bytes());
        for event in &g.sounds[before..] {
            record(&mut hash, &event.offset_ms.to_le_bytes());
        }
        for event in &g.sounds[before..] {
            record(&mut hash, &event.note.command());
        }
        record(&mut hash, g.screen());
        if g.ticks == route.len() + 1 {
            assert_eq!(step + 1, 11862);
            assert_eq!(g.sounds.len(), 6107);
            assert_eq!(
                hash, 0x8160b4fcd7bc4a34,
                "tick, duration, audio or framebuffer changed"
            );
            return;
        }
    }
    panic!("incomplete route after {} ticks", g.ticks);
}

/// Convert one recorded bit mask into held BBC codes.
fn set_controls(g: &mut Game, mask: u8) {
    g.keys.clear();
    for (i, code) in [0x67, 0x66, 0x61, 0x41, 0x62].into_iter().enumerate() {
        if mask & (1 << i) != 0 {
            g.keys.push(code);
        }
    }
}

#[test]
fn last_life_below_screen_reaches_name_entry() {
    let mut g = Game::boot();
    let route = include_bytes!("fixtures/route.bin");
    for step in 0..11862 {
        if g.ticks == 0 {
            g.keys = if step < 20 { vec![0x51] } else { vec![0x30] };
        } else {
            let mask = route[g.ticks - 1];
            set_controls(&mut g, mask);
        }
        g.step();
        if g.ticks == 4600 {
            break;
        }
    }
    assert_eq!(g.ticks, 4600);
    g.set_player_lives(1);
    // Leave the recorded route on level five and fall past the bottom edge.
    for mask in [
        14, 29, 28, 23, 3, 17, 18, 21, 3, 19, 4, 12, 9, 0, 20, 12, 24, 7, 24, 25, 2, 10, 27, 8,
    ] {
        set_controls(&mut g, mask);
        for _ in 0..9 {
            g.step();
        }
    }
    g.keys.clear();
    for _ in 0..1500 {
        if g.entering_name() {
            return;
        }
        g.step();
    }
    panic!("last life did not reach high score entry");
}
