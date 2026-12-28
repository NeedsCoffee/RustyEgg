//! Shared physical key order and saved names. Host-specific scan codes map to the same BBC matrix values.

use Key::{
    A, B, Backspace, C, Comma, D, Down, E, Enter, Escape, F, F1, F2, F3, F4, F5, F6, F7, F8, F9,
    F10, G, H, I, J, K, Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9, L, Left,
    LeftBracket, LeftCtrl, LeftShift, M, Minus, N, O, P, Period, Q, R, Right, RightBracket, S,
    Semicolon, Slash, Space, T, Tab, U, Up, V, W, X, Y, Z,
};
#[cfg(not(any(native_windows, linux_console, target_arch = "wasm32")))]
pub use minifb::Key;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use rustyegg::game::Game;
#[cfg(all(test, not(any(native_windows, target_arch = "wasm32"))))]
use std::fs;
use std::io;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use std::path::Path;
// One scan order for every backend. Columns are the saved key name, BBC
// key number and physical Win32 scan code (bit 8 marks extended keys).
macro_rules! keyboard {
    ($(($key:ident, $code:literal, $scan:literal),)*) => {
        /// Dense host identifier whose discriminant indexes the key table.
        #[cfg(any(native_windows, linux_console, target_arch = "wasm32"))]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Key { $($key,)* }
        #[cfg(any(native_windows, linux_console))]
        pub const SCANS: &[usize] = &[$($scan,)*];
        const NAMES: &str = concat!($(stringify!($key), "\0",)*);
        pub const KEYS: &[(Key, u8)] = &[$(($key, $code),)*];
    };
}
keyboard! {
    (A, 0x41, 0x01E),
    (B, 0x64, 0x030),
    (C, 0x52, 0x02E),
    (D, 0x32, 0x020),
    (E, 0x22, 0x012),
    (F, 0x43, 0x021),
    (G, 0x53, 0x022),
    (H, 0x54, 0x023),
    (I, 0x25, 0x017),
    (J, 0x45, 0x024),
    (K, 0x46, 0x025),
    (L, 0x56, 0x026),
    (M, 0x65, 0x032),
    (N, 0x55, 0x031),
    (O, 0x36, 0x018),
    (P, 0x37, 0x019),
    (Q, 0x10, 0x010),
    (R, 0x33, 0x013),
    (S, 0x51, 0x01F),
    (T, 0x23, 0x014),
    (U, 0x35, 0x016),
    (V, 0x63, 0x02F),
    (W, 0x21, 0x011),
    (X, 0x42, 0x02D),
    (Y, 0x44, 0x015),
    (Z, 0x61, 0x02C),
    (Key0, 0x27, 0x00B),
    (Key1, 0x30, 0x002),
    (Key2, 0x31, 0x003),
    (Key3, 0x11, 0x004),
    (Key4, 0x12, 0x005),
    (Key5, 0x13, 0x006),
    (Key6, 0x34, 0x007),
    (Key7, 0x24, 0x008),
    (Key8, 0x15, 0x009),
    (Key9, 0x26, 0x00A),
    (Space, 0x62, 0x039),
    (Enter, 0x49, 0x01C),
    (LeftShift, 0, 0x02A),
    (LeftCtrl, 1, 0x01D),
    (Tab, 0x60, 0x00F),
    (Escape, 0x70, 0x001),
    (Left, 0x19, 0x14B),
    (Right, 0x79, 0x14D),
    (Up, 0x39, 0x148),
    (Down, 0x29, 0x150),
    (Comma, 0x66, 0x033),
    (Period, 0x67, 0x034),
    (Slash, 0x68, 0x035),
    (Backspace, 0x59, 0x00E),
    (Semicolon, 0x57, 0x027),
    (Minus, 0x17, 0x00C),
    (LeftBracket, 0x38, 0x01A),
    (RightBracket, 0x58, 0x01B),
    (F1, 0x71, 0x03B),
    (F2, 0x72, 0x03C),
    (F3, 0x73, 0x03D),
    (F4, 0x14, 0x03E),
    (F5, 0x74, 0x03F),
    (F6, 0x75, 0x040),
    (F7, 0x16, 0x041),
    (F8, 0x76, 0x042),
    (F9, 0x77, 0x043),
    (F10, 0x20, 0x044),
}

// The browser and saved key files use the same stable names and scan order.
/// Enumerate host keys, BBC codes and stable configuration names together.
pub fn named_keys() -> impl Iterator<Item = (Key, u8, &'static str)> {
    KEYS.iter()
        .zip(NAMES.split_terminator('\0'))
        .map(|(&(key, code), name)| (key, code, name))
}

use rustyegg::game::Control;

/// Validate five distinct bindings and reject the reserved pause key.
pub fn parse(text: &str) -> Option<[u8; 5]> {
    let mut lines = text.lines();
    if lines.next()? != "[Keys]" {
        return None;
    }
    let mut keys = [None; 5];
    for line in lines {
        let (action, name) = line.split_once('=')?;
        let i = Control::POLL.iter().position(|a| a.name() == action)?;
        let (key, code, _) = named_keys().find(|&(_, _, label)| label == name)?;
        if key == H || keys[i].is_some() || keys.contains(&Some(code)) {
            return None;
        }
        keys[i] = Some(code);
    }
    let [Some(right), Some(left), Some(down), Some(up), Some(jump)] = keys else {
        return None;
    };
    Some([right, left, down, up, jump])
}

/// Stage a valid file for boot, leaving absent files at defaults.
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
pub fn load(path: &Path, game: &mut Game) -> io::Result<()> {
    let Some(text) = crate::storage::read_optional(path)? else {
        return Ok(());
    };
    game.restore_keys_on_boot(parse(&text).ok_or(io::ErrorKind::InvalidData)?);
    Ok(())
}

/// Translate polling-order codes to named configuration lines.
pub fn encode(keys: [u8; 5]) -> io::Result<String> {
    let mut text = String::from("[Keys]\n");
    for (action, code) in Control::POLL.into_iter().zip(keys) {
        let (_, _, name) = named_keys()
            .find(|&(_, k, _)| k == code)
            .ok_or(io::ErrorKind::InvalidData)?;
        text.push_str(action.name());
        text.push('=');
        text.push_str(name);
        text.push('\n');
    }
    Ok(text)
}

/// Encode bindings before replacing the per-user file.
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
pub fn save(path: &Path, keys: [u8; 5]) -> io::Result<()> {
    crate::storage::save(path, encode(keys)?)
}

#[cfg(not(native_windows))]
#[test]
fn saved_keys_survive_restart() {
    let path = std::env::temp_dir().join(format!(
        "rustyegg-keys-{}-{}.ini",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut g = Game::desktop();
    save(&path, [0x67, 0x66, 0x61, 0x41, 0x62]).unwrap();
    save(&path, [0x32, 0x41, 0x51, 0x21, 0x62]).unwrap();
    load(&path, &mut g).unwrap();
    let text = fs::read_to_string(&path).unwrap();
    fs::remove_file(path).unwrap();
    g.step();
    assert_eq!(
        std::array::from_fn(|i| g.binding(i)),
        [0x32, 0x41, 0x51, 0x21, 0x62]
    );
    for invalid in ["H", "W", "Unknown", ""] {
        assert!(parse(&text.replace("Down=S", &format!("Down={invalid}"))).is_none());
    }
}

/// Held state and accumulated down edges indexed by backend key number.
#[cfg(any(native_windows, target_arch = "wasm32", linux_console))]
pub struct KeyState<const COUNT: usize> {
    pub held: [bool; COUNT],
    pub pressed: [bool; COUNT],
}

#[cfg(any(native_windows, target_arch = "wasm32", linux_console))]
impl<const COUNT: usize> KeyState<COUNT> {
    /// Begin with all keys released.
    pub fn new() -> Self {
        Self {
            held: [false; COUNT],
            pressed: [false; COUNT],
        }
    }

    /// Latch a rising edge at an in-range index even if released before polling.
    pub fn feed(&mut self, key: usize, down: bool) {
        self.pressed[key] |= down && !self.held[key];
        self.held[key] = down;
    }

    /// Consume press edges while retaining held state.
    pub fn clear_edges(&mut self) {
        self.pressed.fill(false);
    }

    /// Discard held keys as well as edges after focus changes.
    #[cfg(target_arch = "wasm32")]
    pub fn reset(&mut self) {
        self.held.fill(false);
        self.clear_edges();
    }
}
