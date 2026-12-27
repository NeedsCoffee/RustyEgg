// The browser copies strings synchronously and reads pixels and samples before
// the next call. Never retain a JS view across a possible Wasm memory growth.
use crate::{Game, Key, Session, audio::Mixer, keymap, scores};
use std::cell::RefCell;

#[link(wasm_import_module = "browser")]
unsafe extern "C" {
    fn register_key(index: usize, name: *const u8, len: usize);
    fn load(slot: usize, dst: *mut u8, capacity: usize) -> usize;
    fn save(slot: usize, data: *const u8, len: usize);
}

fn read(slot: usize) -> String {
    let mut bytes = [0; 512];
    let len = unsafe { load(slot, bytes.as_mut_ptr(), bytes.len()) };
    String::from_utf8_lossy(&bytes[..len]).into_owned()
}

fn write(slot: usize, encoded: std::io::Result<String>) {
    // Keep the previous browser save if the new record cannot be encoded.
    let Ok(text) = encoded else { return };
    unsafe { save(slot, text.as_ptr(), text.len()) }
}

const KEYS: usize = keymap::KEYS.len();
const FRAMES: usize = 480; // 10 ms at 48 kHz
struct Browser {
    session: Session,
    down: [bool; KEYS],
    pressed: [bool; KEYS],
    mixer: Mixer,
    samples: [f32; FRAMES],
    dirty: bool,
}
thread_local! {
    static APP: RefCell<Browser> = RefCell::new(Browser::new());
}

impl Browser {
    fn new() -> Self {
        let mut game = Game::desktop();
        if let Some(keys) = keymap::parse(&read(0)) {
            game.restore_keys_on_boot(keys);
        }
        if let Some(table) = scores::parse(&read(1)) {
            game.restore_scores_on_boot(table);
        }
        Self {
            session: Session::new(game),
            down: [false; KEYS],
            pressed: [false; KEYS],
            mixer: Mixer::new(48000),
            samples: [0.; FRAMES],
            dirty: true,
        }
    }
}

#[unsafe(no_mangle)]
pub fn init() {
    for (key, _, name) in keymap::named_keys() {
        unsafe { register_key(key as usize, name.as_ptr(), name.len()) }
    }
}

#[unsafe(no_mangle)]
pub fn key(index: usize, held: bool) {
    APP.with_borrow_mut(|app| {
        app.pressed[index] |= held && !app.down[index];
        app.down[index] = held;
    });
}

#[unsafe(no_mangle)]
pub fn clear_keys() {
    APP.with_borrow_mut(|app| {
        app.down.fill(false);
        app.pressed.fill(false);
    });
}

#[unsafe(no_mangle)]
pub fn poll(ms: u32) {
    APP.with_borrow_mut(|app| {
        app.dirty |= app.session.poll(
            ms.into(),
            |k| app.down[k as usize],
            |k| app.pressed[k as usize],
        );
        app.pressed.fill(false);
        for command in app.session.commands.drain(..) {
            app.mixer.command(command, FRAMES);
        }
        let game = &mut app.session.game;
        if let Some(keys) = game.take_completed_keys() {
            write(0, keymap::encode(keys));
        }
        if let Some(table) = game.take_completed_scores() {
            write(1, scores::encode(table));
        }
    });
}

// Resolve touch controls against the current mapping, including custom keys.
#[unsafe(no_mangle)]
pub fn action(index: usize) -> usize {
    APP.with_borrow(|app| {
        let code = app.session.game.binding(index);
        keymap::KEYS
            .iter()
            .find(|(_, value)| *value == code)
            .map_or(Key::Space, |(key, _)| *key) as usize
    })
}

#[unsafe(no_mangle)]
pub fn pixels() -> *const u32 {
    APP.with_borrow_mut(|app| {
        app.dirty = false;
        app.session.pixels.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub fn frame_changed() -> bool {
    APP.with_borrow(|app| app.dirty)
}

#[unsafe(no_mangle)]
pub fn samples() -> *const f32 {
    APP.with_borrow_mut(|app| {
        for sample in &mut app.samples {
            *sample = app.mixer.sample();
        }
        app.samples.as_ptr()
    })
}
