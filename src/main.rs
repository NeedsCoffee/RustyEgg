#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
mod chip;
mod intro;
mod keymap;
#[cfg(windows)]
mod placement;
mod scores;
mod storage;
use minifb::{Key, KeyRepeat, Window, WindowOptions};
use rustyegg::game::Game;
use std::time::{Duration, Instant};

fn render(screen: &[u8], pixels: &mut [u32]) {
    let palette = include_bytes!("../assets/palette.bin");

    for y in 0..256 {
        for x in 0..160 {
            let byte = screen[y / 8 * 640 + x / 2 * 8 + y % 8] >> (1 - x % 2);
            let logical = (byte & 1) | ((byte >> 1) & 2) | ((byte >> 2) & 4) | ((byte >> 3) & 8);
            let rgb = palette[logical as usize] as u32;
            let color = ((rgb & 1) << 16 | (rgb & 2) << 7 | (rgb & 4) >> 2) * 255;
            for line in 2 * y..2 * y + 2 {
                let start = line * 640 + x * 4;
                pixels[start..start + 4].fill(color);
            }
        }
    }
}

fn wait_for_poll(next_poll: &mut Instant) {
    const PERIOD: Duration = Duration::from_millis(10);
    let delay = next_poll.saturating_duration_since(Instant::now());
    if !delay.is_zero() {
        std::thread::sleep(delay);
    }
    // Keep a 100 Hz cadence, skipping missed polls after a stall.
    *next_poll += PERIOD;
    let now = Instant::now();
    if *next_poll <= now {
        *next_poll = now + PERIOD;
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    use Key::*;
    #[cfg(windows)]
    placement::enable_dpi_awareness();
    let options = WindowOptions {
        resize: true,
        scale_mode: minifb::ScaleMode::AspectRatioStretch,
        ..WindowOptions::default()
    };
    let mut window = Window::new("RustyEgg", 640, 512, options)?;
    #[cfg(windows)]
    placement::center(&mut window);
    // minifb's limiter sleeps after processing keys, making the next scan stale.
    window.set_target_fps(0);
    let mut game = Game::desktop();
    let score_path = storage::directory()?.join("highscores.ini");
    let key_path = score_path.with_file_name("keys.ini");
    if let Err(error) = keymap::load(&key_path, &mut game) {
        window.set_title(&format!("RustyEgg - Could not load keys ({error})"));
    }
    if let Err(error) = scores::load(&score_path, &mut game) {
        window.set_title(&format!("RustyEgg - Could not load scores ({error})"));
    }
    let audio = audio::start()
        .map_err(|e| eprintln!("Audio unavailable {e}"))
        .ok();
    let mut pixels = vec![0; 640 * 512];
    let mut intro = intro::Intro::new();
    let started = Instant::now();
    let mut next_poll = started;
    let mut loader = true;
    let mut name = String::new();
    let mut next = Instant::now();
    let mut simulation_ms = 0u64;
    while window.is_open() {
        if loader {
            let field = started.elapsed().as_millis() as usize / 20;
            if window.is_key_pressed(Escape, KeyRepeat::No) {
                if let Some((_, sender)) = &audio {
                    sender.send(audio::Command::SkipIntro)?;
                }
                intro.skip(&mut pixels);
            } else if intro.display(field, &mut pixels) && window.is_key_down(Space) {
                loader = false;
            }
            next = Instant::now();
        } else {
            game.keys.clear();
            for &(k, code) in keymap::KEYS {
                if window.is_key_down(k) {
                    game.keys.push(code);
                }
                if game.entering_name() && window.is_key_pressed(k, KeyRepeat::No) {
                    let c = game.m[0x8000 + code as usize];
                    match k {
                        Enter => {
                            game.name = Some(std::mem::take(&mut name));
                        }
                        Backspace => {
                            name.pop();
                        }
                        _ if (32..127).contains(&c) && name.len() < 8 => {
                            name.push(c.to_ascii_uppercase() as char)
                        }
                        _ => {}
                    }
                }
            }
            if game.entering_name() && game.name.is_none() {
                game.echo_name(&name);
            }
            let now = Instant::now();
            while next <= now {
                let started_playing = game.ticks != 0;
                if game.ticks == 1
                    && simulation_ms == 0
                    && let Some((_, sender)) = &audio
                {
                    sender.send(audio::Command::Begin)?;
                }
                game.step();
                if let Some(keys) = game.take_completed_keys() {
                    match keymap::save(&key_path, keys) {
                        Ok(()) => window.set_title("RustyEgg"),
                        Err(error) => {
                            window.set_title(&format!("RustyEgg - Could not save keys ({error})"))
                        }
                    }
                }
                if let Some(table) = game.take_completed_scores() {
                    match scores::save(&score_path, table) {
                        Ok(()) => window.set_title("RustyEgg"),
                        Err(error) => {
                            window.set_title(&format!("RustyEgg - Could not save scores ({error})"))
                        }
                    }
                }
                for (note, offset) in game.sounds.drain(..).zip(&game.sound_offsets) {
                    if let Some((_, sender)) = &audio {
                        sender.send(audio::Command::Sound(
                            simulation_ms + u64::from(*offset),
                            note,
                        ))?;
                    }
                }
                if started_playing {
                    simulation_ms += u64::from(game.step_ms);
                }
                next += Duration::from_millis(game.step_ms.into());
            }
            render(&game.m[0x3000..0x8000], &mut pixels);
        }
        wait_for_poll(&mut next_poll);
        window.update_with_buffer(&pixels, 640, 512)?;
    }
    Ok(())
}

#[test]
fn display_pixels() {
    let raw = std::fs::read("tests/fixtures/game.bin").unwrap();
    let mut pixels = vec![0; 640 * 512];
    render(&raw[raw.len() - 20480..], &mut pixels);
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
    render(&screen, &mut pixels);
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
