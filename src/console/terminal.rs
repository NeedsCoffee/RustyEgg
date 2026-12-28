//! Linux virtual terminal ownership. Save keyboard and line settings before changing either.

use crate::keymap::{Key, SCANS};
use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};

// Linux uapi: linux/kd.h and linux/vt.h.
const KDSETMODE: libc::c_ulong = 0x4b3a;
const KDGETMODE: libc::c_ulong = 0x4b3b;
const KDGKBMODE: libc::c_ulong = 0x4b44;
const KDSKBMODE: libc::c_ulong = 0x4b45;
const VT_GETSTATE: libc::c_ulong = 0x5603;
const KD_GRAPHICS: i32 = 1;
const K_MEDIUMRAW: i32 = 2;
const F12: usize = 88;
static STOP: AtomicBool = AtomicBool::new(false);

/// Request shutdown without doing I/O from signal context.
extern "C" fn stop(_: i32) {
    STOP.store(true, Ordering::Relaxed);
}

/// Capture errno immediately on a failed terminal operation.
fn checked(status: i32) -> io::Result<()> {
    if status < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

/// Map extended arrows separately from common set-1 positions.
fn code(key: Key) -> usize {
    // The remaining keys in SCANS have identical Linux and PC set-1 codes.
    match key {
        Key::Up => 103,
        Key::Left => 105,
        Key::Right => 106,
        Key::Down => 108,
        _ => SCANS[key as usize],
    }
}

/// Retains partial medium-raw sequences across reads.
struct Keys {
    state: crate::keymap::KeyState<128>,
    extended: u8,
}

impl Keys {
    /// Begin with no held keys or pending extended bytes.
    fn new() -> Self {
        Self {
            state: crate::keymap::KeyState::new(),
            extended: 0,
        }
    }

    /// Discard unsupported extended codes without interpreting their payload as keys.
    fn feed(&mut self, byte: u8) {
        // Keycodes >= 128 are encoded as three bytes, possibly across reads.
        if self.extended > 0 {
            self.extended -= 1;
            return;
        }
        let key = usize::from(byte & 127);
        if key == 0 {
            self.extended = 2;
            return;
        }
        let down = byte < 128;
        self.state.feed(key, down);
    }
}

/// Guard for restoring the active console even after partial activation.
pub struct Terminal {
    saved: libc::termios,
    mode: i32,
    active: bool,
    keys: Keys,
}

impl Terminal {
    /// Reject redirected input and inactive or graphical terminals before taking over.
    pub fn open() -> io::Result<Self> {
        let mut vt = [0u16; 3];
        let mut display = 0i32;
        let mut mode = 0i32;
        let mut saved = std::mem::MaybeUninit::uninit();
        // fd 0 must be the active text VT, never a pty or a compositor's VT.
        // SAFETY: VT_GETSTATE writes three shorts, mode queries write ints. Only assume termios after success.
        let saved = unsafe {
            checked(libc::ioctl(0, VT_GETSTATE, &mut vt)).map_err(|_| io::Error::other(
                "Run from a local Linux text console (/dev/tty1 etc.), not a terminal window or SSH"))?;
            checked(libc::ioctl(0, KDGETMODE, &mut display))?;
            checked(libc::ioctl(0, KDGKBMODE, &mut mode))?;
            checked(libc::tcgetattr(0, saved.as_mut_ptr()))?;
            saved.assume_init()
        };
        if display != 0
            || std::fs::read_link("/proc/self/fd/0")?
                != std::path::Path::new(&format!("/dev/tty{}", vt[0]))
        {
            return Err(io::Error::other(
                "Standard input must be the active Linux text console",
            ));
        }
        Ok(Self {
            saved,
            mode,
            active: false,
            keys: Keys::new(),
        })
    }

    /// Install stop handlers before entering raw keyboard and graphics modes.
    pub fn activate(&mut self) -> io::Result<()> {
        let mut raw = self.saved;
        // Install termination handlers before changing the VT. The main loop
        // performs all restoration outside signal context.
        // SAFETY: The static C signal callback only sets an atomic flag. raw is initialised and mode setters take integers.
        unsafe {
            for signal in [
                libc::SIGINT,
                libc::SIGTERM,
                libc::SIGHUP,
                libc::SIGQUIT,
                libc::SIGTSTP,
            ] {
                if libc::signal(signal, stop as *const () as libc::sighandler_t) == libc::SIG_ERR {
                    return Err(io::Error::last_os_error());
                }
            }
            libc::cfmakeraw(&mut raw);
            raw.c_cc[libc::VMIN] = 0;
            raw.c_cc[libc::VTIME] = 0;
            checked(libc::tcsetattr(0, libc::TCSAFLUSH, &raw))?;
            self.active = true;
            checked(libc::ioctl(0, KDSKBMODE, K_MEDIUMRAW))?;
            checked(libc::ioctl(0, KDSETMODE, KD_GRAPHICS))
        }
    }

    /// Clear press edges once and drain all immediately available input.
    pub fn read_keys(&mut self) -> io::Result<()> {
        self.keys.state.clear_edges();
        let mut bytes = [0; 256];
        let mut input = io::stdin().lock();
        loop {
            let n = input.read(&mut bytes)?;
            if n == 0 {
                break;
            }
            for &byte in &bytes[..n] {
                self.keys.feed(byte);
            }
        }
        Ok(())
    }

    /// Return the held state after the last drain.
    pub fn down(&self, key: Key) -> bool {
        self.keys.state.held[code(key)]
    }

    /// Return the down edge latched during this drain.
    pub fn pressed(&self, key: Key) -> bool {
        self.keys.state.pressed[code(key)]
    }

    /// Recognise termination signals, F12 or left Ctrl+C.
    pub fn quit(&self) -> bool {
        STOP.load(Ordering::Relaxed)
            || self.keys.state.pressed[F12]
            || (self.down(Key::LeftCtrl) && self.pressed(Key::C))
    }
}

impl Drop for Terminal {
    /// Attempt every restoration even if an earlier operation fails.
    fn drop(&mut self) {
        if self.active {
            // Try all three restorations even if one fails on hangup.
            // SAFETY: Restore integer modes and pass the still-live saved termios by reference.
            unsafe {
                for rc in [
                    libc::ioctl(0, KDSKBMODE, self.mode),
                    libc::ioctl(0, KDSETMODE, 0),
                    libc::tcsetattr(0, libc::TCSAFLUSH, &self.saved),
                ] {
                    if rc < 0 {
                        eprintln!("Could not fully restore the text console");
                    }
                }
            }
        }
    }
}

#[test]
fn medium_raw_keys() {
    use crate::keymap::KEYS;
    let mut keys = Keys::new();
    for &(key, _) in KEYS {
        let scan = code(key);
        assert!((1..128).contains(&scan));
        keys.feed(scan as u8);
        assert!(keys.state.held[scan] && keys.state.pressed[scan]);
        keys.state.clear_edges();
        keys.feed(scan as u8);
        assert!(!keys.state.pressed[scan]);
        keys.feed(scan as u8 | 128);
        assert!(!keys.state.held[scan]);
    }
    for byte in [105, 57, 0, 129, 185, 57 | 128] {
        keys.feed(byte);
    }
    assert!(keys.state.held[code(Key::Left)]);
    assert!(!keys.state.held[code(Key::Space)] && keys.state.pressed[code(Key::Space)]);
}
