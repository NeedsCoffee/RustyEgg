//! A local Linux virtual terminal and its active KMS scanout.
mod kms;
mod terminal;

use crate::keymap::Key;
use std::io;

/// Drops scanout before restoring the text terminal.
pub struct Console {
    // Release DRM master before the kernel console resumes drawing.
    display: kms::Display,
    keyboard: terminal::Terminal,
}

impl Console {
    /// Check both resources before switching keyboard and display modes.
    pub fn open() -> io::Result<Self> {
        let mut keyboard = terminal::Terminal::open()?;
        let mut display = kms::Display::open()?;
        keyboard.activate()?;
        display.activate()?;
        Ok(Self { display, keyboard })
    }

    /// Continue until a quit key or termination signal arrives.
    pub fn is_open(&self) -> bool {
        !self.keyboard.quit()
    }

    /// Drain available key events for one poll.
    pub fn read_keys(&mut self) -> io::Result<()> {
        self.keyboard.read_keys()
    }

    /// Query sustained input by physical key.
    pub fn is_key_down(&self, key: Key) -> bool {
        self.keyboard.down(key)
    }

    /// Query a new press since the previous drain.
    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.keyboard.pressed(key)
    }

    /// Submit the latest pixels if scanout needs updating.
    pub fn present(&mut self, pixels: &[u32], changed: bool) -> io::Result<()> {
        self.display.present(pixels, changed)
    }

    /// Route error captions to stderr because the VT has no title bar.
    pub fn set_title(&self, message: &str) {
        if message != "RustyEgg" {
            eprintln!("{message}");
        }
    }
}
