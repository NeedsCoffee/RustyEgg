mod files;
mod sound;
mod window;

use crate::{Game, Session, display, keymap, placement, scores, wait_for_poll};
use std::{process::ExitCode, time::Instant};
use windows_sys::core::w;

pub fn run() -> ExitCode {
    placement::enable_dpi_awareness();
    let mut game = Game::desktop();
    let Some(files) = files::Directory::user() else {
        return ExitCode::FAILURE;
    };
    let mut title = w!("RustyEgg");
    if files
        .load("keys.ini", |s| {
            keymap::parse(s).map(|v| game.restore_keys_on_boot(v))
        })
        .is_err()
    {
        title = w!("RustyEgg - Could not load keys");
    }
    if files
        .load("highscores.ini", |s| {
            scores::parse(s).map(|v| game.restore_scores_on_boot(v))
        })
        .is_err()
    {
        title = w!("RustyEgg - Could not load scores");
    }
    let mut session = Session::new(game);
    session.display = display::Display::desktop();
    let Some(mut window) = window::Window::open(session, title) else {
        return ExitCode::FAILURE;
    };
    let audio = sound::Playback::start();
    let started = Instant::now();
    let mut next_poll = started;
    while window.opened() {
        let changed = {
            let mut session = window.session();
            let changed = session.poll(
                started.elapsed().as_millis() as u64,
                |k| window.down(k),
                |k| window.pressed(k),
            );
            if let Some(audio) = &audio {
                audio.submit(&mut session.commands);
            }
            session.commands.clear();
            if let Some(keys) = session.game.take_completed_keys() {
                window.title(if files.save("keys.ini", keymap::encode(keys)).is_ok() {
                    w!("RustyEgg")
                } else {
                    w!("RustyEgg - Could not save keys")
                });
            }
            if let Some(table) = session.game.take_completed_scores() {
                window.title(
                    if files.save("highscores.ini", scores::encode(table)).is_ok() {
                        w!("RustyEgg")
                    } else {
                        w!("RustyEgg - Could not save scores")
                    },
                );
            }
            changed
        };
        wait_for_poll(&mut next_poll);
        window.present(changed);
    }
    ExitCode::SUCCESS
}
