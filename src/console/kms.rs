//! Linux DRM scanout. Keep the active mode and original routing for restoration when the session exits.

use crate::display::{HEIGHT, WIDTH};
use drm::Device as _;
use drm::buffer::{Buffer, DrmFourcc};
use drm::control::{
    Device, Event, PageFlipFlags, connector, crtc, dumbbuffer::DumbBuffer, framebuffer,
};
use std::fs::File;
use std::io;
use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::fs::OpenOptionsExt;

/// Owns the file descriptor holding DRM master.
struct Card(File);
impl AsFd for Card {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.0.as_fd()
    }
}
impl drm::Device for Card {}
impl Device for Card {}

/// CPU-writable buffer paired with its scanout identifier.
struct Frame {
    buffer: DumbBuffer,
    fb: framebuffer::Handle,
}

impl Frame {
    /// Clear the entire allocation once so unused margins remain black.
    fn new(card: &Card, size: (u32, u32)) -> io::Result<Self> {
        let mut buffer = card.create_dumb_buffer(size, DrmFourcc::Xrgb8888, 32)?;
        card.map_dumb_buffer(&mut buffer)?.fill(0);
        let fb = card.add_framebuffer(&buffer, 24, 32)?;
        Ok(Self { buffer, fb })
    }
}

/// Two alternating buffers with at most one outstanding flip.
pub struct Display {
    card: Card,
    original: crtc::Info,
    outputs: Vec<connector::Handle>,
    frames: [Frame; 2],
    front: usize,
    pending: bool,
    dirty: bool,
    active: bool,
}

impl Display {
    /// Try cards in stable order and report each failure if none works.
    pub fn open() -> io::Result<Self> {
        let mut paths = Vec::new();
        for entry in std::fs::read_dir("/dev/dri")? {
            let entry = entry?;
            if entry.file_name().to_string_lossy().starts_with("card") {
                paths.push(entry.path());
            }
        }
        paths.sort();
        let mut errors = Vec::new();
        for path in paths {
            match Self::open_card(&path) {
                Ok(display) => return Ok(display),
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }
        Err(io::Error::other(format!(
            "No usable DRM/KMS console display. {}",
            errors.join("; ")
        )))
    }

    /// Reserve a connected active controller large enough for the unscaled image.
    fn open_card(path: &std::path::Path) -> io::Result<Self> {
        let card = Card(
            File::options()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(path)?,
        );
        card.acquire_master_lock()?;
        let resources = card.resource_handles()?;
        let mut routed = Vec::new();
        for &handle in resources.connectors() {
            let con = card.get_connector(handle, false)?;
            if let Some(encoder) = con.current_encoder()
                && let Some(crtc) = card.get_encoder(encoder)?.crtc()
            {
                routed.push((handle, crtc, con.state()));
            }
        }
        // Keep the existing mode and clone routing. Do not take over idle outputs.
        for &(_, handle, state) in &routed {
            if state != connector::State::Connected {
                continue;
            }
            let original = card.get_crtc(handle)?;
            let Some(mode) = original.mode() else {
                continue;
            };
            let (w, h) = mode.size();
            if usize::from(w) < WIDTH || usize::from(h) < HEIGHT || original.framebuffer().is_none()
            {
                continue;
            }
            let size = (u32::from(w), u32::from(h));
            let frames = [Frame::new(&card, size)?, Frame::new(&card, size)?];
            let outputs = routed
                .iter()
                .filter(|r| r.1 == handle)
                .map(|r| r.0)
                .collect();
            return Ok(Self {
                card,
                original,
                outputs,
                frames,
                front: 0,
                pending: false,
                dirty: true,
                active: false,
            });
        }
        Err(io::Error::other("no active output of at least 640x512"))
    }

    /// Replace scanout only after the terminal has entered graphics mode.
    pub fn activate(&mut self) -> io::Result<()> {
        self.card.set_crtc(
            self.original.handle(),
            Some(self.frames[0].fb),
            (0, 0),
            &self.outputs,
            self.original.mode(),
        )?;
        self.active = true;
        Ok(())
    }

    /// Defer dirty frames until the previous flip completes without blocking input.
    pub fn present(&mut self, pixels: &[u32], changed: bool) -> io::Result<()> {
        self.dirty |= changed;
        if !self.dirty {
            return Ok(());
        }
        // A slow monitor must not throttle the 100 Hz game/input clock.
        if self.pending {
            match self.card.receive_events() {
                Ok(mut events) => self.pending = !events.any(|e| matches!(e, Event::PageFlip(_))),
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => return Ok(()),
                Err(e) => return Err(e),
            }
            if self.pending {
                return Ok(());
            }
        }
        let next = self.front ^ 1;
        let frame = &mut self.frames[next];
        let (width, height) = frame.buffer.size();
        let pitch = frame.buffer.pitch() as usize;
        {
            let mut map = self.card.map_dumb_buffer(&mut frame.buffer)?;
            scale(pixels, &mut map, width as usize, height as usize, pitch);
        }
        self.card
            .page_flip(self.original.handle(), frame.fb, PageFlipFlags::EVENT, None)?;
        self.pending = true;
        self.dirty = false;
        self.front = next;
        Ok(())
    }
}

impl Drop for Display {
    /// Attempt to restore the original framebuffer before closing the card.
    fn drop(&mut self) {
        if self.active {
            let old = &self.original;
            if let Err(e) = self.card.set_crtc(
                old.handle(),
                old.framebuffer(),
                old.position(),
                &self.outputs,
                old.mode(),
            ) {
                eprintln!("Could not restore the original display: {e}");
            }
        }
        // Closing the DRM fd releases both private framebuffers and dumb buffers.
    }
}

/// Centre integer-scaled XRGB pixels using the device byte pitch, leaving padding untouched.
fn scale(pixels: &[u32], dst: &mut [u8], width: usize, height: usize, pitch: usize) {
    let factor = (width / WIDTH).min(height / HEIGHT);
    let x = (width - WIDTH * factor) / 2;
    let y = (height - HEIGHT * factor) / 2;
    for (row, src) in pixels.as_chunks::<WIDTH>().0.iter().enumerate() {
        for dy in 0..factor {
            let start = (y + row * factor + dy) * pitch + 4 * x;
            let out = &mut dst[start..start + src.len() * 4 * factor];
            if factor == 1 && cfg!(target_endian = "little") {
                out.copy_from_slice(bytemuck::cast_slice(src));
                continue;
            }
            for (group, pixel) in out.chunks_exact_mut(4 * factor).zip(src) {
                group.as_chunks_mut::<4>().0.fill(pixel.to_le_bytes());
            }
        }
    }
}

#[test]
fn scanout_preserves_pixels_borders_and_pitch() {
    let pixels: Vec<u32> = (0..640 * 512).map(|n| n ^ 0xff0080).collect();
    for (w, h, f, x, y) in [
        (640, 512, 1, 0, 0),
        (1366, 768, 1, 363, 128),
        (1920, 1080, 2, 320, 28),
        (1921, 1537, 3, 0, 0),
    ] {
        let pitch = w * 4 + 16;
        let mut dst = vec![0; h * pitch];
        scale(&pixels, &mut dst, w, h, pitch);
        for (j, row) in dst.chunks_exact(pitch).enumerate() {
            for (i, bytes) in row.as_chunks::<4>().0.iter().enumerate() {
                let expected = if (x..x + 640 * f).contains(&i) && (y..y + 512 * f).contains(&j) {
                    pixels[(j - y) / f * 640 + (i - x) / f]
                } else {
                    0
                };
                assert_eq!(*bytes, expected.to_le_bytes(), "at {i},{j} on {w}x{h}");
            }
        }
    }
}
