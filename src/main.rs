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
            pixels: vec![display::color(0); display::WIDTH * display::HEIGHT],
            intro: intro::Intro::new(),
            loader: true,
            name: String::new(),
            next: 0,
            simulation_ms: 0,
            commands: vec![],
        }
    }
    fn deliver_saves<C>(
        &mut self,
        context: &mut C,
        keys: impl FnOnce(&mut C, [u8; 5]),
        scores: impl FnOnce(&mut C, &rustyegg::game::HighScores),
    ) {
        if let Some(keys_to_save) = self.game.take_completed_keys() {
            keys(context, keys_to_save);
        }
        if let Some(table) = self.game.take_completed_scores() {
            scores(context, table);
        }
    }

    fn step_due(
        game: &mut Game,
        commands: &mut Vec<audio::Command>,
        simulation_ms: &mut u64,
        next: &mut u64,
    ) {
        let ticks = game.ticks();
        let started_playing = ticks != 0;
        if ticks == 1 && *simulation_ms == 0 {
            commands.push(audio::Command::Begin);
        }
        game.step();
        let delay = u64::from(game.step_ms());

        for event in game.drain_sounds() {
            commands.push(audio::Command::Sound(
                *simulation_ms + u64::from(event.offset_ms),
                event.note,
            ));
        }
        if started_playing {
            *simulation_ms += delay;
        }
        *next += delay;
    }

    fn edit_name(game: &mut Game, name: &mut String, k: Key, code: u8) {
        use Key::{Backspace, Enter};
        let c = game.key_character(code);
        match k {
            Enter => {
                game.submit_name(std::mem::take(name));
            }
            Backspace => {
                name.pop();
            }
            _ if (32..127).contains(&c) && name.len() < rustyegg::game::NAME_BYTES => {
                name.push(c.to_ascii_uppercase() as char);
            }
            _ => {}
        }
    }

    fn poll(
        &mut self,
        now: u64,
        down: impl Fn(Key) -> bool,
        pressed: impl Fn(Key) -> bool,
    ) -> bool {
        use Key::{Escape, Space};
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
            let field = if skip {
                commands.push(audio::Command::SkipIntro);
                usize::from(intro::LAST_FIELD)
            } else {
                usize::try_from(now).unwrap() / (1000 / intro::FIELD_HZ as usize)
            };
            let progress = intro.advance(field, pixels);
            if !skip && progress.complete && down(Space) {
                *loader = false;
            }
            *next = now;
            progress.changed
        } else {
            let editing = game.entering_name();
            game.clear_keys();
            for &(k, code) in keymap::KEYS {
                if down(k) {
                    game.press_key(code);
                }
                if editing && pressed(k) {
                    Self::edit_name(game, name, k, code);
                }
            }
            if game.awaiting_name() {
                game.echo_name(name);
            }

            while *next <= now {
                Self::step_due(game, commands, simulation_ms, next);
            }
            display.update(game.screen(), pixels)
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
    let mut window = Window::new("RustyEgg", display::WIDTH, display::HEIGHT, options)
        .map_err(|e| e.to_string())?;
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
            u64::try_from(started.elapsed().as_millis()).unwrap(),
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
        session.deliver_saves(
            window,
            |window, keys| match keymap::save(&key_path, keys) {
                Ok(()) => window.set_title("RustyEgg"),
                Err(error) => {
                    window.set_title(&format!("RustyEgg - Could not save keys ({error})"));
                }
            },
            |window, table| match scores::save(&score_path, table) {
                Ok(()) => window.set_title("RustyEgg"),
                Err(error) => {
                    window.set_title(&format!("RustyEgg - Could not save scores ({error})"));
                }
            },
        );
        wait_for_poll(&mut next_poll);
        #[cfg(linux_console)]
        window
            .present(&session.pixels, changed)
            .map_err(|e| e.to_string())?;
        #[cfg(not(linux_console))]
        present_window(window, &session, changed, &mut presented)?;
    }
    Ok(())
}

#[cfg(not(any(native_windows, linux_console, target_arch = "wasm32")))]
fn present_window(
    window: &mut Window,
    session: &Session,
    changed: bool,
    presented: &mut Option<(usize, usize)>,
) -> Result<(), String> {
    let size = window.get_size();
    // Win32 retains the last buffer. Re-select the source on resize
    // even if the game itself has not changed.
    if cfg!(windows) && !changed && *presented == Some(size) {
        window.update();
        return Ok(());
    }
    #[cfg(windows)]
    if *presented == Some(size)
        && let Some(frame) = session.display.repaint(size)
        && repaint::bands(window.get_window_handle(), frame)
    {
        window.update();
        return Ok(());
    }
    *presented = Some(size);
    #[cfg(windows)]
    if let Some(frame) = session.display.compact_frame(size) {
        window
            .update_with_buffer(frame, display::COMPACT_WIDTH, display::COMPACT_HEIGHT)
            .map_err(|e| e.to_string())?;
        return Ok(());
    }
    window
        .update_with_buffer(&session.pixels, display::WIDTH, display::HEIGHT)
        .map_err(|e| e.to_string())?;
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
