#![cfg_attr(
    any(
        target_arch = "wasm32",
        all(native_windows, not(test), panic = "abort")
    ),
    no_main
)]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod audio;
mod chip;
#[cfg(linux_console)]
mod console;
mod display;
mod intro;
mod keymap;
mod loader_audio;
mod loader_logo;
mod loader_text;
#[cfg(native_windows)]
mod native;
#[cfg(windows)]
mod placement;
#[cfg(windows)]
mod repaint;
mod scores;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
mod storage;
#[cfg(target_arch = "wasm32")]
mod web;
use keymap::Key;
#[cfg(not(any(native_windows, linux_console, target_arch = "wasm32")))]
use minifb::{KeyRepeat, Window, WindowOptions};
use rustyegg::game::Game;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

struct Session {
    game: Game,
    display: display::Display,
    pixels: Vec<u32>,
    intro: intro::Intro,
    loader: bool,
    name: String,
    next: u64,
    simulation_ms: u64,
    commands: Vec<audio::Command>,
}

impl Session {
    fn new(game: Game) -> Self {
        Self {
            game,
            display: display::Display::default(),
            pixels: vec![display::color(0); 640 * 512],
            intro: intro::Intro::new(),
            loader: true,
            name: String::new(),
            next: 0,
            simulation_ms: 0,
            commands: vec![],
        }
    }
    fn poll(
        &mut self,
        now: u64,
        down: impl Fn(Key) -> bool,
        pressed: impl Fn(Key) -> bool,
    ) -> bool {
        use Key::*;
        let Self {
            game,
            display,
            pixels,
            intro,
            loader,
            name,
            next,
            simulation_ms,
            commands,
        } = self;
        if *loader {
            let skip = pressed(Escape);
            let changed = intro.pending(if skip { usize::MAX } else { now as usize / 20 });
            let field = now as usize / 20;
            if skip {
                commands.push(audio::Command::SkipIntro);
                intro.skip(pixels);
            } else if intro.display(field, pixels) && down(Space) {
                *loader = false;
            }
            *next = now;
            changed
        } else {
            game.keys.clear();
            for &(k, code) in keymap::KEYS {
                if down(k) {
                    game.keys.push(code);
                }
                if game.entering_name() && pressed(k) {
                    let c = game.m[0x8000 + code as usize];
                    match k {
                        Enter => {
                            game.name = Some(std::mem::take(name));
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
                game.echo_name(name);
            }

            while *next <= now {
                let started_playing = game.ticks != 0;
                if game.ticks == 1 && *simulation_ms == 0 {
                    commands.push(audio::Command::Begin);
                }
                game.step();

                for (note, offset) in game.sounds.drain(..).zip(&game.sound_offsets) {
                    commands.push(audio::Command::Sound(
                        *simulation_ms + u64::from(*offset),
                        note,
                    ));
                }
                if started_playing {
                    *simulation_ms += u64::from(game.step_ms);
                }
                *next += u64::from(game.step_ms);
            }
            display.update(&game.m[0x3000..0x8000], pixels)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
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

#[cfg(all(native_windows, any(test, panic = "unwind")))]
fn main() -> std::process::ExitCode {
    native::run()
}

// The compact GUI build uses the system CRT entry point. It has no
// command-line arguments, console streams or Rust-managed worker threads.
#[cfg(all(native_windows, not(test), panic = "abort"))]
#[unsafe(no_mangle)]
pub extern "C" fn main(_: i32, _: *mut *mut u8) -> i32 {
    i32::from(native::run() != std::process::ExitCode::SUCCESS)
}

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
fn main() -> std::process::ExitCode {
    // Format errors only on failure, without linking every error type's
    // Debug implementation and dynamic error vtable into the desktop app.
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
fn run() -> Result<(), String> {
    #[cfg(linux_console)]
    let mut window = console::Console::open().map_err(|e| e.to_string())?;
    #[cfg(not(linux_console))]
    let mut window = open_window()?;
    run_session(&mut window)
}

#[cfg(not(any(native_windows, linux_console, target_arch = "wasm32")))]
fn open_window() -> Result<Window, String> {
    #[cfg(windows)]
    placement::enable_dpi_awareness();
    let options = WindowOptions {
        resize: true,
        scale_mode: minifb::ScaleMode::AspectRatioStretch,
        ..WindowOptions::default()
    };
    let mut window = Window::new("RustyEgg", 640, 512, options).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    placement::center(&mut window);
    // minifb's limiter sleeps after processing keys, making the next scan stale.
    window.set_target_fps(0);
    Ok(window)
}

#[cfg(linux_console)]
use console::Console as Window;

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
fn run_session(window: &mut Window) -> Result<(), String> {
    let mut game = Game::desktop();
    let score_path = storage::directory()
        .map_err(|e| e.to_string())?
        .join("highscores.ini");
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
    let mut session = Session::new(game);
    #[cfg(windows)]
    {
        session.display = display::Display::desktop();
    }
    let started = Instant::now();
    let mut next_poll = started;
    #[cfg(not(linux_console))]
    let mut presented = None;
    while window.is_open() {
        #[cfg(linux_console)]
        window.read_keys().map_err(|e| e.to_string())?;
        let changed = session.poll(
            started.elapsed().as_millis() as u64,
            |key| window.is_key_down(key),
            #[cfg(not(linux_console))]
            |key| window.is_key_pressed(key, KeyRepeat::No),
            #[cfg(linux_console)]
            |key| window.is_key_pressed(key),
        );
        for command in session.commands.drain(..) {
            if let Some((_, sender)) = &audio {
                sender.send(command).map_err(|e| e.to_string())?;
            }
        }
        let game = &mut session.game;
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
        wait_for_poll(&mut next_poll);
        #[cfg(linux_console)]
        window
            .present(&session.pixels, changed)
            .map_err(|e| e.to_string())?;
        #[cfg(not(linux_console))]
        {
            let size = window.get_size();
            // Win32 retains the last buffer. Re-select the source on resize
            // even if the game itself has not changed.
            if cfg!(windows) && !changed && presented == Some(size) {
                window.update();
                continue;
            }
            #[cfg(windows)]
            if presented == Some(size)
                && let Some(frame) = session.display.compact_frame(size)
                && repaint::bands(
                    window.get_window_handle(),
                    frame,
                    size.0,
                    session.display.dirty_bands(),
                )
            {
                window.update();
                continue;
            }
            presented = Some(size);
            #[cfg(windows)]
            if let Some(frame) = session.display.compact_frame(size) {
                window
                    .update_with_buffer(frame, 320, 256)
                    .map_err(|e| e.to_string())?;
                continue;
            }
            window
                .update_with_buffer(&session.pixels, 640, 512)
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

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
            display::tests::render(&session.game.m[0x3000..0x8000], &mut expected);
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
