use Key::*;
#[cfg(not(target_arch = "wasm32"))]
pub use minifb::Key;
#[cfg(not(target_arch = "wasm32"))]
use rustyegg::game::Game;
use std::io;
#[cfg(not(target_arch = "wasm32"))]
use std::{fs, path::Path};
// Keep browser key identities and BBC scan order tied to the desktop table.
macro_rules! keyboard {
    ($(($key:ident, $code:literal),)*) => {
        #[cfg(target_arch = "wasm32")]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub enum Key { $($key,)* }
        pub const KEYS: &[(Key, u8)] = &[$(($key, $code),)*];
    };
}
keyboard! {
    (A, 0x41),
    (B, 0x64),
    (C, 0x52),
    (D, 0x32),
    (E, 0x22),
    (F, 0x43),
    (G, 0x53),
    (H, 0x54),
    (I, 0x25),
    (J, 0x45),
    (K, 0x46),
    (L, 0x56),
    (M, 0x65),
    (N, 0x55),
    (O, 0x36),
    (P, 0x37),
    (Q, 0x10),
    (R, 0x33),
    (S, 0x51),
    (T, 0x23),
    (U, 0x35),
    (V, 0x63),
    (W, 0x21),
    (X, 0x42),
    (Y, 0x44),
    (Z, 0x61),
    (Key0, 0x27),
    (Key1, 0x30),
    (Key2, 0x31),
    (Key3, 0x11),
    (Key4, 0x12),
    (Key5, 0x13),
    (Key6, 0x34),
    (Key7, 0x24),
    (Key8, 0x15),
    (Key9, 0x26),
    (Space, 0x62),
    (Enter, 0x49),
    (LeftShift, 0),
    (LeftCtrl, 1),
    (Tab, 0x60),
    (Escape, 0x70),
    (Left, 0x19),
    (Right, 0x79),
    (Up, 0x39),
    (Down, 0x29),
    (Comma, 0x66),
    (Period, 0x67),
    (Slash, 0x68),
    (Backspace, 0x59),
    (Semicolon, 0x57),
    (Minus, 0x17),
    (LeftBracket, 0x38),
    (RightBracket, 0x58),
    (F1, 0x71),
    (F2, 0x72),
    (F3, 0x73),
    (F4, 0x14),
    (F5, 0x74),
    (F6, 0x75),
    (F7, 0x16),
    (F8, 0x76),
    (F9, 0x77),
    (F10, 0x20),
}

// Stored in BBC addresses &61 through &65.
const ACTIONS: [&str; 5] = ["Right", "Left", "Down", "Up", "Jump"];

pub fn parse(text: &str) -> Option<[u8; 5]> {
    let mut lines = text.lines();
    if lines.next()? != "[Keys]" {
        return None;
    }
    let mut keys = [None; 5];
    for line in lines {
        let (action, name) = line.split_once('=')?;
        let i = ACTIONS.iter().position(|a| *a == action)?;
        let &(key, code) = KEYS.iter().find(|(key, _)| format!("{key:?}") == name)?;
        if key == H || keys[i].is_some() || keys.contains(&Some(code)) {
            return None;
        }
        keys[i] = Some(code);
    }
    if keys.contains(&None) {
        return None;
    }
    Some(keys.map(Option::unwrap))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load(path: &Path, game: &mut Game) -> io::Result<()> {
    let text = match fs::read_to_string(path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    game.restore_keys_on_boot(parse(&text).ok_or(io::ErrorKind::InvalidData)?);
    Ok(())
}

pub fn encode(keys: [u8; 5]) -> io::Result<String> {
    let mut text = String::from("[Keys]\n");
    for (action, code) in ACTIONS.into_iter().zip(keys) {
        let (key, _) = KEYS
            .iter()
            .find(|(_, k)| *k == code)
            .ok_or(io::ErrorKind::InvalidData)?;
        text.push_str(&format!("{action}={key:?}\n"));
    }
    Ok(text)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save(path: &Path, keys: [u8; 5]) -> io::Result<()> {
    let text = encode(keys)?;
    fs::create_dir_all(path.parent().unwrap())?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&temp, text)?;
    fs::rename(temp, path)
}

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
    assert_eq!(&g.m[0x61..0x66], &[!0x32, !0x41, !0x51, !0x21, !0x62]);
    for invalid in ["H", "W", "Unknown", ""] {
        assert!(parse(&text.replace("Down=S", &format!("Down={invalid}"))).is_none());
    }
}
