//! A local Linux virtual terminal and its active KMS scanout.
mod kms;
mod terminal;

use crate::keymap::Key;
use std::io;

pub struct Console {
    // Release DRM master before the kernel console resumes drawing.
    display: kms::Display,
    keyboard: terminal::Terminal,
}

impl Console {
    pub fn open() -> io::Result<Self> {
        let mut keyboard = terminal::Terminal::open()?;
        let mut display = kms::Display::open()?;
        keyboard.activate()?;
        display.activate()?;
        Ok(Self { display, keyboard })
    }

    pub fn is_open(&self) -> bool {
        !self.keyboard.quit()
    }

    pub fn read_keys(&mut self) -> io::Result<()> {
        self.keyboard.read_keys()
    }

    pub fn is_key_down(&self, key: Key) -> bool {
        self.keyboard.down(key)
    }

    pub fn is_key_pressed(&self, key: Key) -> bool {
        self.keyboard.pressed(key)
    }

    pub fn present(&mut self, pixels: &[u32], changed: bool) -> io::Result<()> {
        self.display.present(pixels, changed)
    }

    pub fn set_title(&self, message: &str) {
        if message != "RustyEgg" {
            eprintln!("{message}");
        }
    }
}
