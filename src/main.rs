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

    fn step_due(&mut self) {
        let ticks = self.game.ticks();
        if ticks == 1 && self.simulation_ms == 0 {
            self.commands.push(audio::Command::Begin);
        }
        self.game.step();
        let delay = u64::from(self.game.step_ms());

        for event in self.game.drain_sounds() {
            self.commands.push(audio::Command::Sound(
                self.simulation_ms + u64::from(event.offset_ms),
                event.note,
            ));
        }
        if ticks != 0 {
            self.simulation_ms += delay;
        }
        self.next += delay;
    }

    fn edit_name(&mut self, k: Key, code: u8) {
        use Key::{Backspace, Enter};
        let c = self.game.key_character(code);
        match k {
            Enter => {
                self.game.submit_name(std::mem::take(&mut self.name));
            }
            Backspace => {
                self.name.pop();
            }
            _ if (32..127).contains(&c) && self.name.len() < rustyegg::game::NAME_BYTES => {
                self.name.push(c.to_ascii_uppercase() as char);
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
        if self.loader {
            let skip = pressed(Escape);
            let field = if skip {
                self.commands.push(audio::Command::SkipIntro);
                usize::from(intro::LAST_FIELD)
            } else {
                usize::try_from(now).unwrap() / (1000 / intro::FIELD_HZ as usize)
            };
            let progress = self.intro.advance(field, &mut self.pixels);
            if !skip && progress.complete && down(Space) {
                self.loader = false;
            }
            self.next = now;
            return progress.changed;
        }

        let editing = self.game.entering_name();
        self.game.clear_keys();
        for &(k, code) in keymap::KEYS {
            if down(k) {
                self.game.press_key(code);
            }
            if editing && pressed(k) {
                self.edit_name(k, code);
            }
        }
        if self.game.awaiting_name() {
            self.game.echo_name(&self.name);
        }

        while self.next <= now {
            self.step_due();
        }
        self.display.update(self.game.screen(), &mut self.pixels)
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
    let directory = storage::directory().map_err(|e| e.to_string())?;
    let score_path = directory.join("highscores.ini");
    let key_path = directory.join("keys.ini");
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

#[cfg(test)]
#[path = "../tests/session/mod.rs"]
mod tests;
