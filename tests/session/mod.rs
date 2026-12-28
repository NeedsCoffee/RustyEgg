use super::*;

#[test]
fn display_pixels() {
    let raw = std::fs::read("tests/fixtures/game.bin").unwrap();
    let mut pixels = vec![0; 640 * 512];
    display::Display::default().update(&raw[raw.len() - 20480..], &mut pixels);
    let reference = std::fs::read("tests/fixtures/static.rgba").unwrap();
    for (i, &actual) in pixels.iter().enumerate() {
        let start = ((64 + i / 640) * 1024 + 200 + i % 640) * 4;
        let rgb = &reference[start..start + 3];
        let expected = u32::from_be_bytes([0, rgb[0], rgb[1], rgb[2]]);
        assert_eq!(actual, expected, "pixel {i}");
    }
}

#[test]
fn mode_two_preserves_every_edge_pixel() {
    let mut screen = [0u8; 20480];
    // Alternating MODE 2 colours mark both pixels of each packed byte.
    for y in 0..256 {
        for pair in 0..80 {
            if y == 0 || y == 255 || pair == 0 || pair == 79 {
                screen[y / 8 * 640 + pair * 8 + y % 8] = 0x06;
            }
        }
    }
    let mut pixels = vec![u32::MAX; 640 * 512];
    display::Display::default().update(&screen, &mut pixels);
    for (i, pixel) in pixels.into_iter().enumerate() {
        let (x, y) = (i % 640, i / 640);
        let expected = if (8..632).contains(&x) && (2..510).contains(&y) {
            0
        } else if x % 8 < 4 {
            0xffff00
        } else {
            0xff00ff
        };
        assert_eq!(pixel, expected, "display position ({x}, {y})");
    }
}

#[test]
#[ignore = "writes a native reference for tools/test-web.mjs"]
fn web_reference() {
    use std::io::{BufWriter, Write};
    let mut reference = BufWriter::new(std::fs::File::create("target/web-reference.bin").unwrap());
    let mut session = Session::new(Game::desktop());
    let mut mixer = audio::Mixer::new(48000);
    for tick in 0..1200 {
        replay_poll(&mut session, tick);
        for command in session.commands.drain(..) {
            mixer.command(command, 480);
        }
        for _ in 0..480 {
            reference.write_all(&mixer.sample().to_le_bytes()).unwrap();
        }
        if tick % 50 == 0 {
            for pixel in &session.pixels {
                let [_, r, g, b] = pixel.to_be_bytes();
                reference.write_all(&[r, g, b, 255]).unwrap();
            }
        }
    }
    reference.flush().unwrap();
    assert!(session.game.ticks > 100, "Replay must reach gameplay");
}

#[test]
#[ignore = "release-mode session benchmark without audio mixing or presentation"]
fn benchmark_session() {
    for _ in 0..5 {
        let mut session = Session::new(Game::desktop());
        let start = Instant::now();
        for tick in 0..1200 {
            replay_poll(&mut session, tick);

            std::hint::black_box(&session.pixels);
        }
        println!("{:?}", start.elapsed());
    }
}

#[cfg(test)]
fn replay_poll(session: &mut Session, tick: u64) -> bool {
    let held = |key| match key {
        Key::Escape => tick == 80,
        Key::Space => (90..100).contains(&tick) || (710..740).contains(&tick),
        Key::S => (130..260).contains(&tick),
        Key::Key1 => (280..430).contains(&tick),
        Key::Period => (610..840).contains(&tick),
        _ => false,
    };
    session.poll(tick * 10, held, |key| key == Key::Escape && tick == 80)
}

#[test]
fn replay_preserves_every_presented_frame() {
    let mut session = Session::new(Game::desktop());
    #[cfg(windows)]
    {
        session.display = display::Display::desktop();
    }
    let mut presented = session.pixels.clone();
    let mut expected = presented.clone();
    #[cfg(windows)]
    let mut repainted = vec![u32::MAX; 320 * 256];
    for tick in 0..1200 {
        let loader = session.loader;
        let changed = replay_poll(&mut session, tick);
        if changed {
            presented.copy_from_slice(&session.pixels);
        }
        if loader {
            expected.copy_from_slice(&session.pixels);
        } else {
            display::tests::render(session.game.screen(), &mut expected);
        }
        assert!(presented == expected, "display mismatch at poll {tick}");
        #[cfg(windows)]
        if !loader {
            let compact = session.display.compact_frame((800, 640)).unwrap();
            if changed {
                for (band, (dst, src)) in repainted
                    .as_chunks_mut::<{ 320 * 8 }>()
                    .0
                    .iter_mut()
                    .zip(compact.as_chunks::<{ 320 * 8 }>().0)
                    .enumerate()
                {
                    if session.display.dirty_bands() & (1 << band) != 0 {
                        dst.copy_from_slice(src);
                    }
                }
            }
            for (row, source) in expected
                .as_chunks::<1280>()
                .0
                .iter()
                .zip(repainted.as_chunks::<320>().0)
            {
                for (x, &pixel) in source.iter().enumerate() {
                    assert_eq!(row[2 * x..2 * x + 2], [pixel; 2], "top row at poll {tick}");
                    assert_eq!(
                        row[640 + 2 * x..642 + 2 * x],
                        [pixel; 2],
                        "bottom row at poll {tick}"
                    );
                }
            }
        }
    }
}
