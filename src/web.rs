//! Wasm boundary for web/engine.mjs. JS owns storage and scheduling, Rust owns the reusable output buffers.

// The browser copies strings synchronously and reads pixels and samples before
// the next call. Never retain a JS view across a possible Wasm memory growth.
use crate::{Game, Key, Session, audio::Mixer, keymap, scores};
use std::cell::RefCell;

#[link(wasm_import_module = "browser")]
// SAFETY: The matching JS imports copy within the supplied lengths before returning.
unsafe extern "C" {
    /// Register one key by borrowing its UTF-8 name.
    fn register_key(index: usize, name: *const u8, len: usize);
    /// Copy at most capacity bytes and return the count.
    fn load(slot: usize, dst: *mut u8, capacity: usize) -> usize;
    /// Copy one encoded record into browser storage.
    fn save(slot: usize, data: *const u8, len: usize);
}

const KEY_SLOT: usize = 0;
const SCORE_SLOT: usize = 1;
const SAVE_CAPACITY: usize = 512;

/// Parse a bounded UTF-8 save, ignoring invalid records.
fn read<T>(slot: usize, parse: impl FnOnce(&str) -> Option<T>) -> Option<T> {
    let mut bytes = [0; SAVE_CAPACITY];
    // SAFETY: load receives exclusive access to the stack array up to its exact capacity.
    let len = unsafe { load(slot, bytes.as_mut_ptr(), bytes.len()) };
    parse(std::str::from_utf8(&bytes[..len]).ok()?)
}

/// Keep the previous record if encoding fails.
fn write(slot: usize, encoded: std::io::Result<String>) {
    // Keep the previous browser save if the new record cannot be encoded.
    let Ok(text) = encoded else { return };
    // SAFETY: save copies the UTF-8 bytes before text drops.
    unsafe { save(slot, text.as_ptr(), text.len()) }
}

const KEYS: usize = keymap::KEYS.len();
const DEVICE_HZ: u32 = 48_000;
const FRAMES: usize = DEVICE_HZ as usize * rustyegg::game::Note::SERVICE_MS as usize / 1000;
/// One session with latched input, mixer and a single service interval of samples.
struct Browser {
    session: Session,
    keys: keymap::KeyState<KEYS>,
    mixer: Mixer,
    samples: [f32; FRAMES],
    dirty: bool,
}
thread_local! {
    static APP: RefCell<Browser> = RefCell::new(Browser::new());
}

impl Browser {
    /// Stage valid browser records for restoration after boot.
    fn new() -> Self {
        let mut game = Game::desktop();
        if let Some(keys) = read(KEY_SLOT, keymap::parse) {
            game.restore_keys_on_boot(keys);
        }
        if let Some(table) = read(SCORE_SLOT, scores::parse) {
            game.restore_scores_on_boot(table);
        }
        Self {
            session: Session::new(game),
            keys: keymap::KeyState::new(),
            mixer: Mixer::new(DEVICE_HZ),
            samples: [0.; FRAMES],
            dirty: true,
        }
    }
}

/// Publish physical key names and indices to JavaScript.
#[unsafe(no_mangle)]
pub extern "C" fn init() {
    for (key, _, name) in keymap::named_keys() {
        // SAFETY: The imported registrar decodes the borrowed name synchronously.
        unsafe { register_key(key as usize, name.as_ptr(), name.len()) }
    }
}

/// Feed an index from init, which must fit the registered key table.
#[unsafe(no_mangle)]
pub extern "C" fn key(index: usize, held: bool) {
    APP.with_borrow_mut(|app| {
        app.keys.feed(index, held);
    });
}

/// Release held keys and pending edges on focus loss.
#[unsafe(no_mangle)]
pub extern "C" fn clear_keys() {
    APP.with_borrow_mut(|app| {
        app.keys.reset();
    });
}

/// Advance to elapsed milliseconds and deliver audio and saves before returning.
#[unsafe(no_mangle)]
pub extern "C" fn poll(ms: u32) {
    APP.with_borrow_mut(|app| {
        app.dirty |= app.session.poll(
            ms.into(),
            |k| app.keys.held[k as usize],
            |k| app.keys.pressed[k as usize],
        );
        app.keys.clear_edges();
        for command in app.session.commands.drain(..) {
            app.mixer.command(command, FRAMES);
        }
        app.session.deliver_saves(
            &mut (),
            |_, keys| write(KEY_SLOT, keymap::encode(keys)),
            |_, table| write(SCORE_SLOT, scores::encode(table)),
        );
    });
}

// Resolve touch controls against the current mapping, including custom keys.
/// Resolve a valid touch action through current bindings, panicking for an invalid index.
#[unsafe(no_mangle)]
pub extern "C" fn action(index: usize) -> usize {
    APP.with_borrow(|app| {
        let code = app
            .session
            .game
            .checked_binding(index)
            .expect("invalid touch action");
        keymap::KEYS
            .iter()
            .find(|(_, value)| *value == code)
            .map_or(Key::Space, |(key, _)| *key) as usize
    })
}

/// Acknowledge the dirty flag and borrow the current RGB words for immediate copying.
#[unsafe(no_mangle)]
pub extern "C" fn pixels() -> *const u32 {
    APP.with_borrow_mut(|app| {
        app.dirty = false;
        app.session.pixels.as_ptr()
    })
}

/// Whether a poll has requested presentation since the last pixel read.
#[unsafe(no_mangle)]
pub extern "C" fn frame_changed() -> bool {
    APP.with_borrow(|app| app.dirty)
}

/// Advance one 48 kHz mono block and borrow it until the next render.
#[unsafe(no_mangle)]
pub extern "C" fn samples() -> *const f32 {
    APP.with_borrow_mut(|app| {
        for sample in &mut app.samples {
            *sample = app.mixer.sample();
        }
        app.samples.as_ptr()
    })
}
