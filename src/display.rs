//! Expand packed game bytes for presentation. Reuse both the previous image and any compact Windows copy.

use rustyegg::game::{LOGICAL_HEIGHT, LOGICAL_WIDTH};
pub const WIDTH: usize = LOGICAL_WIDTH * 4;
pub const HEIGHT: usize = LOGICAL_HEIGHT * 2;
pub const COMPACT_WIDTH: usize = WIDTH / 2;
#[cfg(windows)]
pub const COMPACT_HEIGHT: usize = LOGICAL_HEIGHT;

// Store pixels in the format consumed by each platform.
/// Expand a three-bit physical colour to native RGB or little-endian browser RGBA.
pub const fn color(rgb: u32) -> u32 {
    let native = ((rgb & 1) << 16 | (rgb & 2) << 7 | (rgb & 4) >> 2) * 255;
    if cfg!(target_arch = "wasm32") {
        (native.swap_bytes() >> 8) | 0xff00_0000
    } else {
        native
    }
}

/// Gather alternating bits into a logical palette index.
const fn decode(byte: usize) -> u32 {
    let logical = (byte & 1) | ((byte >> 1) & 2) | ((byte >> 2) & 4) | ((byte >> 3) & 8);
    color(include_bytes!("../assets/palette.bin")[logical] as u32)
}

/// Incremental decoder retaining the last packed screen and changed band mask.
#[derive(Default)]
pub struct Display {
    pairs: Vec<[u32; 8]>,
    previous: Vec<u8>,
    compact: Vec<u32>,
    dirty_bands: u32,
}

/// Borrowed compact image, client width and one dirty bit per eight logical rows.
#[cfg(windows)]
pub struct Repaint<'a> {
    pub frame: &'a [u32],
    pub width: usize,
    pub mask: u32,
}

impl Display {
    /// Offer a partial repaint only for a compatible compact frame.
    #[cfg(windows)]
    pub fn repaint(&self, size: (usize, usize)) -> Option<Repaint<'_>> {
        let frame = self.compact_frame(size)?;
        Some(Repaint {
            frame,
            width: size.0,
            mask: self.dirty_bands(),
        })
    }

    /// Allocate the additional Windows image used for verified stretch ratios.
    #[cfg(windows)]
    pub fn desktop() -> Self {
        Self {
            compact: vec![0; COMPACT_WIDTH * COMPACT_HEIGHT],
            ..Self::default()
        }
    }

    /// Borrow the compact image only at scales with matching GDI output.
    #[cfg(windows)]
    pub fn compact_frame(&self, (width, height): (usize, usize)) -> Option<&[u32]> {
        // GDI rounds some stretches differently (including 480x384).
        // Limit the smaller source to pixel-verified scales 4 through 12.
        if !self.previous.is_empty()
            && !self.compact.is_empty()
            && (512..=1536).contains(&height)
            && height.is_multiple_of(128)
            && width == height / 128 * LOGICAL_WIDTH
        {
            Some(&self.compact)
        } else {
            None
        }
    }

    /// Read the band mask from the last decoded change.
    #[cfg(windows)]
    pub const fn dirty_bands(&self) -> u32 {
        self.dirty_bands
    }

    /// Expand changed bytes into a full persistent pixel buffer and report any change.
    pub fn update(&mut self, screen: &[u8], pixels: &mut [u32]) -> bool {
        use rustyegg::game::{BAND_BYTES, BAND_HEIGHT, SCREEN_BYTES};
        const _: () = assert!(SCREEN_BYTES == BAND_BYTES * u32::BITS as usize);
        assert_eq!(screen.len(), SCREEN_BYTES);
        if self.previous == screen {
            return false;
        }
        // Generate the expanded palette once, keeping the 8 KiB table out of the binary.
        if self.pairs.is_empty() {
            self.pairs = (0..256)
                .map(|i| {
                    let left = decode(i >> 1);
                    let right = decode(i);
                    [left, left, left, left, right, right, right, right]
                })
                .collect();
        }
        self.dirty_bands = 0;
        let first = self.previous.is_empty();
        self.previous.resize(screen.len(), 0);
        // Each eight-byte column holds two logical pixels across eight scanlines.
        for (band, (source, old)) in screen
            .as_chunks::<BAND_BYTES>()
            .0
            .iter()
            .zip(self.previous.as_chunks_mut::<BAND_BYTES>().0)
            .enumerate()
        {
            if !first && source == old {
                continue;
            }
            self.dirty_bands |= 1 << band;
            for (x, column) in source.as_chunks::<BAND_HEIGHT>().0.iter().enumerate() {
                let offset = x * BAND_HEIGHT;
                if !first && column == &old[offset..offset + BAND_HEIGHT] {
                    continue;
                }
                for (line, &byte) in column.iter().enumerate() {
                    if !first && old[offset + line] == byte {
                        continue;
                    }
                    let row = band * BAND_HEIGHT + line;
                    let start = row * 2 * WIDTH + x * 8;
                    let pair = &self.pairs[byte as usize];
                    if !self.compact.is_empty() {
                        let dest = row * COMPACT_WIDTH + x * 4;
                        self.compact[dest..dest + 4]
                            .copy_from_slice(&[pair[0], pair[0], pair[4], pair[4]]);
                    }
                    pixels[start..start + 8].copy_from_slice(pair);
                    pixels[start + WIDTH..start + WIDTH + 8].copy_from_slice(pair);
                }
            }
            old.copy_from_slice(source);
        }
        true
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Decode a fresh frame for independent incremental comparisons.
    pub(crate) fn render(screen: &[u8], pixels: &mut [u32]) {
        let palette = include_bytes!("../assets/palette.bin");

        for y in 0..256 {
            for x in 0..160 {
                let byte = screen[y / 8 * 640 + x / 2 * 8 + y % 8] >> (1 - x % 2);
                let logical =
                    (byte & 1) | ((byte >> 1) & 2) | ((byte >> 2) & 4) | ((byte >> 3) & 8);
                let rgb = palette[logical as usize] as u32;
                let color = ((rgb & 1) << 16 | (rgb & 2) << 7 | (rgb & 4) >> 2) * 255;
                for line in 2 * y..2 * y + 2 {
                    let start = line * 640 + x * 4;
                    pixels[start..start + 4].fill(color);
                }
            }
        }
    }

    #[test]
    fn incremental_frames_match_full_decode() {
        let mut display = Display::default();
        let mut pixels = vec![u32::MAX; 640 * 512];
        let mut expected = pixels.clone();
        let mut screen = vec![0; 20480];
        for frame in 0..5 {
            match frame {
                0 => (),
                1 => {
                    for (i, b) in screen.iter_mut().enumerate() {
                        *b = i as u8;
                    }
                }
                2 => {
                    for i in [0, 7, 8, 639, 640, 20479] {
                        screen[i] ^= 255;
                    }
                }
                3 => screen.fill(0),
                _ => screen[20479] = 6,
            }
            assert!(display.update(&screen, &mut pixels));
            render(&screen, &mut expected);
            assert!(pixels == expected, "frame {frame}");
            assert!(!display.update(&screen, &mut pixels));
        }
    }
}

#[cfg(all(test, windows))]
#[test]
fn compact_source_requires_matching_gdi_scaling() {
    let mut display = Display::desktop();
    assert!(display.compact_frame((800, 640)).is_none());
    display.update(&[0; 20480], &mut vec![0; 640 * 512]);
    for size in [
        (160, 128),
        (480, 384),
        (501, 401),
        (625, 500),
        (800, 641),
        (801, 640),
    ] {
        assert!(display.compact_frame(size).is_none(), "{size:?}");
    }
    for scale in 4..=12 {
        assert!(display.compact_frame((160 * scale, 128 * scale)).is_some());
    }
}
