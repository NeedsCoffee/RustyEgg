//! Teletext boot and instruction fields. Character visibility can change partway through a scan.

use crate::display::color;

// MODE 7 uses a 6x10 character ROM, with diagonal smoothing and a 16-dot cell.
/// Expand one ROM or mosaic scanline with teletext smoothing.
fn glyph(code: u8, line: usize, mosaic: bool) -> u16 {
    let row = |y: usize| {
        if y >= 20 {
            return 0;
        }
        let bits = if mosaic {
            let block = (code & 31) | ((code & 64) >> 1);
            let shift = match y / 2 {
                0..=2 => 0,
                3..=6 => 2,
                _ => 4,
            };
            if matches!(y / 2, 2 | 6 | 9) {
                0
            } else {
                ((block >> shift) & 1) * 6 + ((block >> (shift + 1)) & 1) * 48
            }
        } else {
            include_bytes!("../../assets/teletext.bin")[(code as usize - 32) * 10 + y / 2]
        };
        let mut dots = 0u16;
        for j in 0..6 {
            if bits & (1 << j) != 0 {
                dots |= 3 << (2 * j);
            }
        }
        dots
    };
    let mut bits = row(line);
    if !mosaic {
        let near = match line {
            0 => 0,
            even if even.is_multiple_of(2) => row(even - 1),
            odd => row(odd + 1),
        };
        bits |= ((bits >> 1) & near & !(near >> 1)) | ((bits << 1) & near & !(near << 1));
    }
    bits
}

/// Paint the selected glyph with foreground and background colours.
fn cell(pixels: &mut [u32], x: usize, y: usize, code: u8, fg: u32, bg: u32, mosaic: bool) {
    let bits = glyph(code, y % 20, mosaic);
    for i in 0..16 {
        let first_bit = i * 3 / 4;
        let last_bit = (i * 3 + 2) / 4;
        let mask = (1 << first_bit) | (1 << last_bit);
        let mut colour = 0;
        if bits & mask != 0 {
            colour |= fg;
        }
        if bits & mask != mask {
            colour |= bg;
        }
        pixels[(8 + y) * 640 + x + i] = color(colour);
    }
}

const CHAIN_COMMAND: &[u8] = b">CLOSE_0:CHAIN \"CHUCKIE\"";
const BOOT: [(usize, &[u8]); 8] = [
    (1, b"BBC Computer 32K"),
    (3, b"Acorn DFS"),
    (5, b"BASIC"),
    (7, b">*BASIC"),
    (8, b"BASIC"),
    (10, b">PAGE=&1900"),
    (11, b">*FX21"),
    (12, CHAIN_COMMAND),
];

/// Find the first visible boot field at this character and scanline.
const fn boot_field(row: usize, j: usize, y: usize) -> usize {
    let start = match row {
        1 | 3 => 0,
        5 => 40,
        7 if j == 0 => 40,
        7 | 8 | 10 => 51,
        11 if j == 0 => 51,
        12 if j == 23 && y < 8 => 53,
        _ => 52,
    };
    start + ((start ^ y) & 1)
}

/// Resolve the instruction reveal down to a partial character.
const fn instruction_field(r: usize, j: usize, l: usize) -> usize {
    match r {
        24 => 1187,
        6 => 1188,
        7 | 9 | 10 => 1189,
        11 if j < 5 || (j == 5 && l >= 6) || (j == 6 && l >= 12) => 1189,
        11 | 13 | 14 => 1190,
        15 if j < 9 || (j == 9 && l >= 10) => 1190,
        _ => 1191,
    }
}

/// Paint the header artwork for one raster line.
fn paint_header(p: &mut [u32], row: usize, l: usize) {
    for (col, chars) in [(5, [0xfe, 0xaf, 0xfd]), (33, [0xff, 0xaf, 0xa5])] {
        for (j, ch) in chars.into_iter().enumerate() {
            let c = match row {
                1 => ch,
                2 => [255, 252, 255][j],
                _ => [255, 160, 255][j],
            };
            if col == 5 || j < 4 - row {
                cell(p, (col + j) * 16 - 8, row * 20 + l, c, 5, 3, true);
            }
        }
    }
    if row == 2 {
        for (j, &c) in b"Chuckie Egg".iter().enumerate() {
            cell(p, 15 * 16 - 8 + j * 16, 40 + l, c, 3, 4, false);
        }
    }
}

/// Recreate the visible boot text and cursor for this field.
pub fn boot(p: &mut [u32], t: usize) {
    let left = if t == 78 { 28 } else { 16 };
    for (row, text) in BOOT {
        for (j, &ch) in text.iter().enumerate() {
            for y in 0..20 {
                if t >= boot_field(row, j, y) {
                    cell(p, left + j * 16, row * 20 + y, ch, 7, 0, false);
                }
            }
        }
    }
    for (start, end, x, y) in [
        (2, 18, 0, 5),
        (34, 40, 0, 5),
        (40, 50, 1, 7),
        (66, 80, 0, 13),
    ] {
        for line in 0..2 {
            if t >= start + line && t < end + line {
                let i = (8 + y * 20 + 18 + line) * 640 + left + 16 * x;
                p[i..i + 16].fill(color(7));
            }
        }
    }
}

const INSTRUCTIONS: [(usize, usize, &[u8]); 11] = [
    (6, 5, b"       \x86A game of skill"),
    (7, 5, b"     \x86for\x831\x86to\x834\x86players"),
    (9, 5, b"\x85 Use the direction and jump"),
    (10, 5, b"\x85 keys to guide your man and"),
    (11, 5, b"\x85 collect a dozen eggs!"),
    (13, 5, b"\x86You may redefine all direction"),
    (14, 5, b"\x86keys but some combinations are"),
    (15, 5, b"\x86not possible due to keyboard"),
    (16, 5, b"\x86clashes. Just try another set."),
    (18, 5, b"     Press SPACE to start"),
    (24, 3, b"  Copyright (C) A&F Software 1983"),
];

/// Draw the progressively revealed instruction screen.
pub fn instructions(p: &mut [u32], t: usize) {
    if t == 1174 || t == 1175 {
        for y in 388..402 {
            if t == 1174 || y % 2 == 0 {
                p[y * 640 + 506..y * 640 + 520].fill(color(7));
            }
        }
    }
    for parity in 0..2 {
        let field = t - ((t ^ parity) & 1);
        if field < 1175 {
            continue;
        }
        let last = [6, 7, 9, 10, 12, 13, 15, 16, 18, 20, 21, 23, 24][field.min(1187) - 1175];
        for row in 0..=last {
            for l in (parity..20).step_by(2) {
                let i = (8 + row * 20 + l) * 640;
                let partial = row == last && field < 1187;
                let full = partial && matches!(field, 1175 | 1184);
                p[i + 8..i + 632].fill(color(3));
                if (1..=3).contains(&row) {
                    p[i + 184..i + 456].fill(color(4));
                    paint_header(p, row, l);
                } else if (5..24).contains(&row) && !full {
                    let end = if partial && field != 1182 && !(field == 1180 && l >= 4) {
                        632
                    } else {
                        600
                    };
                    p[i + 40..i + end].fill(color(0));
                }
            }
        }
        for (r, col, text) in INSTRUCTIONS {
            let mut fg = if r == 24 { 4 } else { 7 };
            for (j, &ch) in text.iter().enumerate() {
                if ch >= 128 {
                    fg = u32::from(ch & 7);
                    continue;
                }
                for l in (parity..20).step_by(2) {
                    let first = instruction_field(r, j, l);
                    if field >= first {
                        cell(
                            p,
                            (col + j) * 16 - 8,
                            r * 20 + l,
                            ch,
                            fg,
                            if r == 24 { 3 } else { 0 },
                            false,
                        );
                    }
                }
            }
        }
    }
}

// During MODE 7 -> MODE 5 the ULA switches before the old screen clears.
// The last rows briefly decode the BASIC command line as packed graphics.
/// Reproduce residual command bytes during the teletext to graphics switch.
pub fn switch(pixels: &mut [u32], field: usize) {
    if field == 78 {
        for y in 447..512 {
            for x in (0..640).step_by(4) {
                let colour = match y {
                    447 | 449 if x < 636 => 7,
                    450..=455 if x < 620 => 7,
                    456.. if x < 12 => 0,
                    468.. if x % 16 == 4 => 3,
                    466 | 467 if x >= 356 && x % 16 == 4 => 3,
                    456..=481 => 7,
                    482 | 483 if x < 400 || x % 16 != 0 => 7,
                    484 | 485 if x < 524 && x % 16 == 12 => 7,
                    _ => 0,
                };
                pixels[y * 640 + x..y * 640 + x + 4].fill(color(colour));
            }
        }
    } else {
        pixels[22 * 640 + 12..22 * 640 + 44].fill(color(7));
        pixels[23 * 640 + 12..23 * 640 + 44].fill(color(7));
        if field != 79 {
            return;
        }
        for (y, col, bytes, columns, pad) in [
            (464usize, 31usize, &[184u8, 38][..], 31usize..32, 0),
            (472, 17, b"BASIC", 16..24, b' '),
            (488, 12, CHAIN_COMMAND, 9..16, b' '),
            (504, 2, b"", 2..40, b' '),
        ] {
            for j in columns {
                if y == 504 && (8..34).contains(&j) {
                    continue;
                }
                for line in 0..8 {
                    if y == 472 && j == 16 && line < 4 || y == 504 && line >= 4 {
                        continue;
                    }
                    let byte = (j * 8 + line)
                        .checked_sub(col * 8)
                        .and_then(|index| bytes.get(index))
                        .copied()
                        .unwrap_or(pad);
                    for k in 0..4 {
                        let bits = byte >> (3 - k);
                        let colour = [0, 1, 3, 7][(bits & 1 | ((bits >> 3) & 2)) as usize];
                        for dy in 0..2 {
                            let x = 12 + j * 16 + 4 * k;
                            if x < 640 {
                                let i = (y + line * 2 + dy) * 640 + x;
                                pixels[i..i + 4].fill(color(colour));
                            }
                        }
                    }
                }
            }
        }
    }
}
