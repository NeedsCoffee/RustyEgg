use super::Game;
use super::PixelPosition;
use super::Sprite;
use super::drawing::next_row;
#[cfg(test)]
use super::trace_sites as sites;

// XOR draws and erases a sprite with the same operation.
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
