//! BBC Mode 2 stores two interleaved pixels per byte in eight-scanline bands.
const WIDTH: usize = 160;
const HEIGHT: usize = 256;
const BAND_HEIGHT: usize = 8;
const BAND_BYTES: usize = WIDTH / 2 * BAND_HEIGHT;
pub(super) const SCREEN_BYTES: usize = WIDTH / 2 * HEIGHT;

pub(super) fn column_offset(x: usize) -> usize {
    x / 2 * BAND_HEIGHT
}

pub(super) fn offset(x: usize, y: usize) -> usize {
    y / BAND_HEIGHT * BAND_BYTES + column_offset(x) + y % BAND_HEIGHT
}

pub(super) fn next_row(offset: usize) -> (usize, bool) {
    let band_end = offset % BAND_HEIGHT == BAND_HEIGHT - 1;
    let stride = if band_end {
        BAND_BYTES - BAND_HEIGHT + 1
    } else {
        1
    };
    (offset + stride, band_end)
}

pub(super) fn clear_window(
    screen: &mut [u8; SCREEN_BYTES],
    (left, top, right, bottom): (usize, usize, usize, usize),
) {
    // Clearing includes both pixels in each boundary byte.
    for y in top..=bottom {
        for index in (offset(left, y)..=offset(right, y)).step_by(BAND_HEIGHT) {
            screen[index] = 0;
        }
    }
}

fn packed_ink(ink: u8) -> u8 {
    (0..4).fold(0, |packed, bit| {
        packed | (((ink >> bit) & 1) << (2 * bit + 1))
    })
}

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
