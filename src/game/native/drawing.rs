use super::Caption;
use super::Game;
use super::pixel_position;
use super::select_sprite;
use super::sprite::xor_sprite;

// Keyboard labels are length-prefixed strings, except printable characters
// (quoted) and function keys (f0 through f9).
pub(super) fn key_label(g: &mut Game, code: u8) {
    if code < 2 {
        let shift = code == 0;
        g.cycles += if shift { 21 } else { 22 };
        draw_caption(
            g,
            #[cfg(test)]
            2734,
            if shift {
                Caption::Shift
            } else {
                Caption::Control
            },
        );
    } else {
        snapshot!(g, y = code);
        let key = g.key_character(code);
        g.cycles += 17;
        if (33..127).contains(&key) {
            #[cfg(test)]
            {
                g.push(key);
                g.a = 39;
            }
            g.emit(
                #[cfg(test)]
                2563,
                39,
            );
            #[cfg(test)]
            {
                g.pop();
                g.a = key;
            }
            g.emit(
                #[cfg(test)]
                2567,
                key,
            );
            g.emit(
                #[cfg(test)]
                2572,
                39,
            );
            snapshot!(g, c = false);
            g.cycles += 36;
        } else {
            g.cycles += if key < 33 { 2 } else { 6 };
            let labels = [
                (0, Caption::Tab),
                (1, Caption::CapsLock),
                (2, Caption::ShiftLock),
                (27, Caption::Escape),
                (32, Caption::Space),
                (127, Caption::Delete),
                (13, Caption::Return),
                (139, Caption::Copy),
                (140, Caption::LeftArrow),
                (141, Caption::RightArrow),
                (142, Caption::DownArrow),
                (143, Caption::UpArrow),
            ];
            if let Some(i) = labels.iter().position(|&(code, _)| code == key) {
                g.cycles += 17 + 5 * i as u64;
                draw_caption(
                    g,
                    #[cfg(test)]
                    2734,
                    labels[i].1,
                );
            } else {
                g.cycles += 60;
                snapshot!(g, c = key >= 128);
                if (128..138).contains(&key) {
                    #[cfg(test)]
                    {
                        g.push(key);
                        g.a = b'f';
                    }
                    g.emit(
                        #[cfg(test)]
                        2721,
                        b'f',
                    );
                    #[cfg(test)]
                    {
                        g.pop();
                        g.a = key - 80;
                    }
                    g.emit(
                        #[cfg(test)]
                        2728,
                        key - 80,
                    );
                    g.cycles += 36;
                } else {
                    g.cycles += if key < 128 { 5 } else { 9 };
                }
            }
        }
    }
    snapshot!(g, a = g.nz(g.state.value));
    g.cycles += 9;
}

fn bound_key(g: &mut Game, code: u8) {
    snapshot!(g, x = !g.a);
    #[cfg(test)]
    {
        g.state.index = code;
    }
    g.cycles += 10;
    key_label(g, code);
}
pub(super) const KEY_PROMPTS: [(usize, Caption); 5] = [
    (3, Caption::Up),
    (2, Caption::Down),
    (1, Caption::Left),
    (0, Caption::Right),
    (4, Caption::Jump),
];

pub(super) fn show_bindings(g: &mut Game) {
    #[cfg(test)]
    {
        g.state.source = 0x8000u16.to_le_bytes();
    }
    #[cfg(test)]
    let mut calls = (2994..).step_by(12);
    for (slot, label) in KEY_PROMPTS {
        #[cfg(test)]
        let call = calls.next().unwrap();
        draw_caption(
            g,
            #[cfg(test)]
            call,
            label,
        );
        let code = g.binding(slot);
        snapshot!(g, a = !code);
        traced!(call + 5, bound_key(g, code));
    }
    draw_caption(
        g,
        #[cfg(test)]
        3054,
        Caption::Pause,
    );
    g.cycles += 117;
}
pub(super) fn next_row(g: &mut Game, offset: usize) -> usize {
    let band_end = offset % 8 == 7;
    let next = offset + if band_end { 640 - 7 } else { 1 };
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

pub(super) fn draw_tile(g: &mut Game, x: u8, y: u8, sprite: u8) {
    #[cfg(test)]
    {
        g.push(sprite);
        g.x = (g.x << 3) | ((g.x >> 6) & 3);
        g.y = (g.y << 3) | 7;
    }
    let size = super::Board::TILE_SIZE;
    // Off-board columns retain the two high bits folded into the pixel offset.
    let left = x.wrapping_mul(size) + x / 64;
    let top = y.wrapping_mul(size) + (size - 1);
    let position = traced!(6685, pixel_position(g, left, top));
    #[cfg(test)]
    {
        g.pop();
        g.a = sprite;
    }
    let image = traced!(6689, select_sprite(g, sprite));
    traced!(6692, xor_sprite(g, position, image));
    g.cycles += 59;
}

pub(super) fn draw_caption(g: &mut Game, #[cfg(test)] call: u16, caption: Caption) {
    #[cfg(test)]
    {
        [g.x, g.y] = caption.address().to_le_bytes();
    }
    traced!(call, print_string(g, caption));
}
fn print_string(g: &mut Game, caption: Caption) {
    let (bytes, extra) = caption.content();
    let mut commands = [0; 64];
    let output = &mut commands[..bytes.len()];
    output.copy_from_slice(bytes);
    match caption {
        Caption::Palette => output[1..3].copy_from_slice(&g.state.palette),
        Caption::NameLine => output[7..9].copy_from_slice(&g.state.name_line),
        Caption::ScoreLine => output[4..6].copy_from_slice(&g.state.score_line),
        _ => {}
    }
    #[cfg(test)]
    {
        g.state.screen_ptr = caption.address().to_le_bytes();
        g.state.text_length = bytes.len() as u8;
    }
    for &byte in output.iter() {
        g.emit(
            #[cfg(test)]
            6709,
            byte,
        );
    }
    g.cycles += 21 + 19 * bytes.len() as u64 + extra;
    #[cfg(test)]
    {
        g.y = bytes.len() as u8;
        g.nz(0);
        g.c = true;
    }
}

pub(super) fn show_player_number(g: &mut Game, #[cfg(test)] call: u16) {
    snapshot!(g, a = g.nz(g.state.player + 49), c = false);
    g.emit(
        #[cfg(test)]
        call,
        g.state.player + 49,
    );
}
