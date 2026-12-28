//! VDU text and XOR sprites share packed screen memory. Each path also charges the original display work.

use super::super::assets::SpriteId;
use super::super::input::Control;
use super::Caption;
use super::Game;
use super::pixel_position;
use super::select_sprite;
#[cfg(test)]
use super::trace_sites as sites;
use super::{PixelPosition, Sprite};

// Keyboard labels are length-prefixed strings, except printable characters
// (quoted) and function keys (f0 through f9).
/// Render a matrix key using the caption or character convention for its class.
pub(super) fn key_label(g: &mut Game, code: u8) {
    use super::super::input::{KeyLabel, Modifier};
    let key = g.key_character(code);
    let label = KeyLabel::decode(code, key);
    if let KeyLabel::Modifier(modifier) = label {
        let shift = modifier == Modifier::Shift;
        g.cycles += if shift { 21 } else { 22 };
        at_site!(
            g,
            sites::KEY_LABEL_SITE_DRAW_CAPTION,
            draw_caption(
                g,
                if shift {
                    Caption::Shift
                } else {
                    Caption::Control
                }
            )
        );
    } else {
        snapshot!(g, y = code);
        g.cycles += 17;
        draw_non_modifier(g, label, key);
    }
    snapshot!(g, a = g.nz(g.state.value));
    g.cycles += 9;
}

/// Preserve the cost of each unsuccessful lookup even when the label is unknown.
fn draw_non_modifier(g: &mut Game, label: super::super::input::KeyLabel, key: u8) {
    use super::super::input::KeyLabel;
    if matches!(label, KeyLabel::Printable) {
        #[cfg(test)]
        {
            g.push(key);
            g.a = 39;
        }
        at_site!(g, sites::KEY_LABEL_SITE_EMIT, g.emit(39));
        #[cfg(test)]
        {
            g.pop();
            g.a = key;
        }
        at_site!(g, sites::KEY_LABEL_SITE_EMIT_2, g.emit(key));
        at_site!(g, sites::KEY_LABEL_SITE_EMIT_3, g.emit(39));
        snapshot!(g, c = false);
        g.cycles += 36;
        return;
    }
    g.cycles += if key < 33 { 2 } else { 6 };
    if let KeyLabel::Special(i, caption) = label {
        g.cycles += 17 + 5 * i as u64;
        at_site!(
            g,
            sites::KEY_LABEL_SITE_DRAW_CAPTION_2,
            draw_caption(g, caption)
        );
        return;
    }
    g.cycles += 60;
    snapshot!(g, c = key >= 128);
    if let KeyLabel::Function(number) = label {
        #[cfg(test)]
        {
            g.push(key);
            g.a = b'f';
        }
        at_site!(g, sites::KEY_LABEL_SITE_EMIT_4, g.emit(b'f'));
        #[cfg(test)]
        {
            g.pop();
            g.a = b'0' + number;
        }
        at_site!(g, sites::KEY_LABEL_SITE_EMIT_5, g.emit(b'0' + number));
        g.cycles += 36;
    } else {
        g.cycles += if key < 128 { 5 } else { 9 };
    }
}

/// Account for the binding lookup before rendering its label.
fn bound_key(g: &mut Game, code: u8) {
    snapshot!(g, x = !g.a);
    #[cfg(test)]
    {
        g.state.index = code;
    }
    g.cycles += 10;
    key_label(g, code);
}
pub(super) const KEY_PROMPTS: [(Control, Caption); 5] = [
    (Control::Up, Caption::Up),
    (Control::Down, Caption::Down),
    (Control::Left, Caption::Left),
    (Control::Right, Caption::Right),
    (Control::Jump, Caption::Jump),
];

/// Draw controls in prompt order rather than input scan order.
pub(super) fn show_bindings(g: &mut Game) {
    #[cfg(test)]
    {
        g.state.source = 0x8000u16.to_le_bytes();
    }
    #[cfg(test)]
    let mut calls = (sites::KEY_PROMPT_BASE..).step_by(12);
    for (slot, label) in KEY_PROMPTS {
        #[cfg(test)]
        let call = calls.next().unwrap();
        at_site!(g, call, draw_caption(g, label));
        let code = g.state.bindings.key(slot);
        snapshot!(g, a = !code);
        traced!(call + 5, bound_key(g, code));
    }
    at_site!(
        g,
        sites::SHOW_BINDINGS_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::Pause)
    );
    g.cycles += 117;
}

/// Advance one scanline including the extra band-crossing cost.
const fn next_row(g: &mut Game, offset: usize) -> usize {
    let (next, band_end) = crate::game::mode2::next_row(offset);
    g.cycles += if band_end { 40 } else { 23 };
    #[cfg(test)]
    {
        g.state.scanline = (next % 8) as u8;
        g.state.screen_ptr = (0x3000 + next as u16).to_le_bytes();
        if band_end {
            g.c = false;
            g.a = g.nz(g.state.screen_ptr[1]);
        } else {
            g.a = g.state.scanline;
            g.nz(g.state.screen_ptr[0]);
        }
    }
    next
}

/// Convert a tile position into a sprite origin.
pub(super) fn draw_tile(g: &mut Game, x: u8, y: u8, sprite: SpriteId) {
    #[cfg(test)]
    {
        g.push(sprite.code());
        g.x = (g.x << 3) | ((g.x >> 6) & 3);
        g.y = (g.y << 3) | 7;
    }
    let size = super::Board::TILE_SIZE;
    // Off-board columns retain the two high bits folded into the pixel offset.
    let left = x.wrapping_mul(size) + x / 64;
    let top = y.wrapping_mul(size) + (size - 1);
    let position = traced!(
        sites::DRAW_TILE_TO_PIXEL_POSITION,
        pixel_position(g, left, top)
    );
    #[cfg(test)]
    {
        g.pop();
        g.a = sprite.code();
    }
    let image = traced!(sites::DRAW_TILE_TO_SELECT_SPRITE, select_sprite(g, sprite));
    traced!(
        sites::DRAW_TILE_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
    g.cycles += 59;
}

/// Submit a caption with the original call overhead.
pub(super) fn draw_caption(g: &mut Game, caption: Caption) {
    #[cfg(test)]
    let call = g.trace_site;
    #[cfg(test)]
    {
        [g.x, g.y] = caption.address().to_le_bytes();
    }
    traced!(call, print_string(g, caption));
}

/// Substitute palette or row parameters without allocating a modified caption.
fn print_string(g: &mut Game, caption: Caption) {
    let (bytes, extra) = caption.content();
    let coordinate;
    let (prefix, value, suffix): (&[u8], &[u8], &[u8]) = match &caption {
        Caption::Palette(entry) => (&bytes[..1], entry, &bytes[3..]),
        Caption::NameLine(y) => {
            coordinate = y.to_le_bytes();
            (&bytes[..7], &coordinate, &bytes[9..])
        }
        Caption::ScoreLine(y) => {
            coordinate = y.to_le_bytes();
            (&bytes[..4], &coordinate, &[])
        }
        _ => (bytes, &[], &[]),
    };
    #[cfg(test)]
    {
        g.state.screen_ptr = caption.address().to_le_bytes();
        g.state.text_length = bytes.len() as u8;
    }
    for &byte in prefix.iter().chain(value).chain(suffix) {
        at_site!(g, sites::PRINT_STRING_SITE_EMIT, g.emit(byte));
    }
    g.cycles += 21 + 19 * bytes.len() as u64 + extra;
    #[cfg(test)]
    {
        g.y = bytes.len() as u8;
        g.nz(0);
        g.c = true;
    }
}

/// Emit the one-based player digit.
pub(super) fn show_player_number(g: &mut Game) {
    #[cfg(test)]
    let call = g.trace_site;
    snapshot!(g, a = g.nz(g.state.player + 49), c = false);
    at_site!(g, call, g.emit(g.state.player + 49));
}

// XOR draws and erases a sprite with the same operation.
/// Walk monochrome rows and toggle only set pixels in the selected ink.
pub(super) fn xor_sprite(
    g: &mut Game,
    position: PixelPosition,
    image: &Sprite,
    colour: crate::game::state::SpriteColour,
) {
    let mut base = position.offset;
    g.cycles += image.read_surcharge;
    let mut rows = image.rows.chunks_exact(image.stride);
    while let Some(row) = rows.next() {
        let first = usize::from(position.half);
        // Each packed byte draws eight pixels. Starting on the second
        // pixel changes the fixed cost. Set pixels incur an extra XOR.
        g.cycles += 344 * image.stride as u64 + if first == 0 { 14 } else { 40 };
        for (byte, &bits) in row.iter().enumerate() {
            for bit in 0..8 {
                let pixel = first + byte * 8 + bit;
                let set = bits & (128 >> bit) != 0;
                if set {
                    // Clipping suppresses the write but never the cycle charge.
                    let (dst, _written) = crate::game::mode2::xor_pixel(
                        &mut g.state.screen,
                        base,
                        pixel,
                        colour.mask(pixel),
                    );
                    #[cfg(test)]
                    if let Some(value) = _written {
                        g.a = value;
                    }
                    g.cycles += super::timing::sprite_pixel(base, dst);
                }
                #[cfg(test)]
                {
                    if byte + 1 == image.stride && bit == 7 {
                        g.c = set;
                    } else if pixel % 2 == 1 {
                        g.a = 2;
                    } else if bit == 7 {
                        g.a = 8;
                    }
                }
            }
        }
        if rows.len() == 0 {
            #[cfg(test)]
            {
                let last = first + image.stride * 8 - 1;
                let half = (last % 2) as u8;
                let mask = colour.mask(last);
                g.x = g.nz(0);
                g.y = (last / 2 * 8) as u8;
                g.state.source = (image.address + image.rows.len() as u16).to_le_bytes();
                g.state.height = 0;
                g.state.pixel_count = 2 - half;
                g.state.pixel_mask = mask;
                g.state.scratch[0] = 0;
                g.state.scratch[1] = 0;
                g.state.scratch[4] = 0;
            }

            g.cycles += 7;
            return;
        }
        g.cycles += 9;
        base = traced!(sites::XOR_SPRITE_TO_NEXT_ROW, next_row(g, base));
    }
}
