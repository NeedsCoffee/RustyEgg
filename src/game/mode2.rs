//! Packed BBC display memory. Sprite coordinates rise from the bottom while screen rows count down.

//! BBC Mode 2 stores two interleaved pixels per byte in eight-scanline bands.
pub(super) const INITIALISE: [u8; 4] = [22, 2, 5, 5];
pub(super) const CLEAR_GRAPHICS: u8 = 16;
pub(super) const RESET_WINDOWS: u8 = 26;
pub(super) const BELL: u8 = 7;
/// Logical pixels per scanline.
pub const WIDTH: usize = 160;
/// Logical scanlines per frame.
pub const HEIGHT: usize = 256;
/// Interleaved scanlines per character row.
pub const BAND_HEIGHT: usize = 8;
/// Packed bytes in one character row.
pub const BAND_BYTES: usize = WIDTH / 2 * BAND_HEIGHT;
/// Total packed bytes before desktop scaling.
pub const SCREEN_BYTES: usize = WIDTH / 2 * HEIGHT;

/// Locate the eight-byte column containing a pixel pair.
pub(super) const fn column_offset(x: usize) -> usize {
    x / 2 * BAND_HEIGHT
}

/// Address a top-origin pixel pair within the interleaved image.
pub(super) const fn offset(x: usize, y: usize) -> usize {
    y / BAND_HEIGHT * BAND_BYTES + column_offset(x) + y % BAND_HEIGHT
}

/// Advance a scanline and report a band boundary.
pub(super) const fn next_row(offset: usize) -> (usize, bool) {
    let band_end = offset % BAND_HEIGHT == BAND_HEIGHT - 1;
    let stride = if band_end {
        BAND_BYTES - BAND_HEIGHT + 1
    } else {
        1
    };
    (offset + stride, band_end)
}

/// Graphics clipping limits for VDU operations.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Window {
    left: usize,
    top: usize,
    right: usize,
    bottom: usize,
}

impl Window {
    const FULL: Self = Self {
        left: 0,
        top: 0,
        right: WIDTH - 1,
        bottom: HEIGHT - 1,
    };
}

/// Stateful decoder for commands split across individual output bytes.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Decoder {
    bytes: [u8; 10],
    used: usize,
    pub(super) cursor: (usize, usize),
    ink: u8,
    bounds: Window,
}

impl Default for Decoder {
    /// Start with the full drawing area.
    fn default() -> Self {
        Self {
            bytes: [0; 10],
            used: 0,
            cursor: (0, 0),
            ink: 7,
            bounds: Window::FULL,
        }
    }
}

impl Decoder {
    /// Whether the next byte starts a new operation.
    pub(super) const fn at_command_start(&self) -> bool {
        self.used == 0
    }

    /// Collect parameters and execute a complete VDU operation.
    pub(super) fn write(&mut self, screen: &mut [u8; SCREEN_BYTES], b: u8) {
        self.bytes[self.used] = b;
        self.used += 1;
        let v = &self.bytes[..self.used];
        let len = match v[0] {
            17 | 22 => 2,
            18 | 31 => 3,
            19 | 25 => 6,
            23 => 10,
            24 => 9,
            28 | 29 => 5,
            _ => 1,
        };
        if v.len() < len {
            return;
        }
        let coord = |i: usize| usize::from(u16::from_le_bytes([v[i], v[i + 1]]));
        match v[0] {
            22 | 26 => {
                self.bounds = Window::FULL;
                if v[0] == 22 {
                    screen.fill(0);
                }
            }
            24 => {
                self.bounds = Window {
                    left: coord(1) / 8,
                    top: HEIGHT - 1 - coord(7) / 4,
                    right: coord(5) / 8,
                    bottom: HEIGHT - 1 - coord(3) / 4,
                };
            }
            16 => clear_window(screen, self.bounds),
            18 => self.ink = v[2],
            25 => self.cursor = (coord(2) / 8, HEIGHT - 1 - coord(4) / 4),
            13 => self.cursor.0 = 0,
            10 => self.cursor.1 += 8,
            32..=127 => {
                draw_character(screen, self.cursor, b, self.ink);
                self.cursor.0 += 8;
            }
            _ => {}
        }
        self.used = 0;
        self.bytes.fill(0);
    }
}

/// Clear the selected region of packed display memory.
fn clear_window(
    screen: &mut [u8; SCREEN_BYTES],
    Window {
        left,
        top,
        right,
        bottom,
    }: Window,
) {
    // Clearing includes both pixels in each boundary byte.
    for y in top..=bottom {
        for index in (offset(left, y)..=offset(right, y)).step_by(BAND_HEIGHT) {
            screen[index] = 0;
        }
    }
}

/// Spread colour bits into interleaved Mode 2 positions.
fn packed_ink(ink: u8) -> u8 {
    (0..4).fold(0, |packed, bit| {
        packed | (((ink >> bit) & 1) << (2 * bit + 1))
    })
}

/// Rasterise a font glyph into packed screen bytes.
pub(super) fn draw_character(
    screen: &mut [u8; SCREEN_BYTES],
    (x, y): (usize, usize),
    code: u8,
    ink: u8,
) {
    let font = include_bytes!("../../assets/font.bin");
    let glyph = &font.as_chunks::<8>().0[usize::from(code - 32)];
    let foreground = packed_ink(ink);
    let masks = [0xaa, 0x55];
    let colours = [foreground, foreground >> 1];
    for (row, &bits) in glyph.iter().take(HEIGHT.saturating_sub(y)).enumerate() {
        for col in 0..8.min(WIDTH.saturating_sub(x)) {
            let half = (x + col) % 2;
            let pixel = &mut screen[offset(x + col, y + row)];
            *pixel &= !masks[half];
            if bits & (0x80 >> col) != 0 {
                *pixel |= colours[half];
            }
        }
    }
}

/// Byte offset and pixel parity for sprite drawing.
#[derive(Clone, Copy)]
pub(super) struct PixelPosition {
    pub(super) offset: usize,
    pub(super) half: u8,
}

impl PixelPosition {
    /// Invert the vertical game coordinate before addressing screen memory.
    pub(super) fn from_game(x: u8, y: u8) -> Self {
        Self {
            offset: offset(usize::from(x), HEIGHT - 1 - usize::from(y)),
            half: x % 2,
        }
    }
}

/// Toggle a pixel without disturbing its neighbour.
pub(super) fn xor_pixel(
    screen: &mut [u8; SCREEN_BYTES],
    base: usize,
    pixel: usize,
    mask: u8,
) -> (usize, Option<u8>) {
    let dst = base + column_offset(pixel);
    let written = screen.get_mut(dst).map(|byte| {
        *byte ^= mask;
        *byte
    });
    (dst, written)
}
