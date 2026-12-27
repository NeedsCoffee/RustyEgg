use super::Caption;
use super::Game;
use super::Hen;
use super::LAYOUTS;
use super::actors::{probe, store_tile};
use super::drawing::{draw_caption, draw_tile};
use super::pixel_position;
use super::players::{init_player, load_player, reset_state};
use super::scores::draw_digit;
use super::select_sprite;
use super::sprite::xor_sprite;
use super::{Pickup, Tile};
use crate::game::state::SpriteColour;

pub(super) fn draw_level(g: &mut Game) {
    g.emit(
        #[cfg(test)]
        6967,
        16,
    );
    traced!(6970, draw_hud(g));
    let layout = &LAYOUTS[usize::from(g.state.layout)];
    #[cfg(test)]
    {
        g.state.level_ptr = layout.address.to_le_bytes();
    }
    g.cycles += layout.read_surcharge;
    g.state.hen_count = layout.hen_count;
    #[cfg(not(test))]
    {
        g.state.lifts = layout.lift.is_some();
    }
    #[cfg(test)]
    {
        g.state.lifts = u8::from(layout.lift.is_some());
    }
    #[cfg(test)]
    {
        g.state.platforms = layout.platforms.len() as u8;
        g.state.ladders = layout.ladders.len() as u8;
        g.state.grain_count = layout.grain.len() as u8;
    }
    g.state.board.clear();
    g.cycles += 3944;
    for ladder in [false, true] {
        g.state.colour = if ladder {
            SpriteColour::MAGENTA
        } else {
            SpriteColour::GREEN
        };
        let spans = if ladder {
            layout.ladders
        } else {
            layout.platforms
        };
        for &[fixed, first, last] in spans {
            g.cycles += 41;
            for pos in first..=last {
                let (x, y) = if ladder { (fixed, pos) } else { (pos, fixed) };
                snapshot!(g, x = x, y = y);
                if ladder {
                    let cell = probe(
                        g,
                        #[cfg(test)]
                        7116,
                        x,
                        y,
                    );
                    g.cycles += 42;
                    if let Some(sprite) = cell.terrain_sprite() {
                        // Erase the platform under a ladder before drawing it.
                        g.state.colour = SpriteColour::GREEN;
                        snapshot!(g, x = x);
                        traced!(7127, draw_tile(g, x, y, sprite));
                        g.state.colour = SpriteColour::MAGENTA;
                        snapshot!(g, a = 1);
                        g.cycles += 21;
                    } else {
                        g.cycles += 1;
                    }
                    #[cfg(test)]
                    {
                        g.a |= 2;
                        g.x = x;
                        g.y = y;
                    }
                    traced!(7142, store_tile(g, x, y, cell.with_ladder()));
                    snapshot!(g, a = 2, y = y);
                } else {
                    snapshot!(g, a = 1);
                    traced!(7064, store_tile(g, x, y, Tile::Platform));
                    g.cycles += 23;
                }
                snapshot!(g, x = x);
                traced!(
                    if ladder { 7151 } else { 7069 },
                    draw_tile(g, x, y, if ladder { 2 } else { 1 })
                );
                g.cycles += 12 + u64::from(pos != last);
            }
            #[cfg(test)]
            {
                g.state.work[2] = 255;
            }
            g.cycles += 8;
        }
        g.cycles -= 1;
        if !ladder {
            g.cycles += 11;
        }
    }
    if let Some(lift) = layout.lift {
        g.state.lift.x = lift * super::Board::TILE_SIZE;
        g.cycles += 27;
    } else {
        g.cycles += 7;
    }
    g.state.eggs = 0;
    g.cycles += 19;
    for kind in [Pickup::Egg, Pickup::Grain] {
        let grain = kind == Pickup::Grain;
        #[cfg(test)]
        let call = if grain { 7296 } else { 7227 };
        let items = if grain {
            layout.grain
        } else {
            layout.eggs.as_slice()
        };
        let colour = kind.colour();
        let sprite = kind.sprite();
        let count = items.len() as u8;
        g.state.colour = colour;
        for (item, &[x, y]) in items.iter().enumerate() {
            let i = item as u8;
            #[cfg(test)]
            {
                g.state.work[0] = x;
                g.state.work[1] = y;
            }
            g.cycles += 52 + u64::from(grain) + u64::from(i + 1 < count);
            if g.state.active_record().collected(kind, i) {
                g.cycles += 1;
                continue;
            }
            let tile = Tile::Item(kind, i);
            snapshot!(g, x = x, y = y, a = tile.byte());
            traced!(if grain { 7296 } else { 7227 }, store_tile(g, x, y, tile));
            snapshot!(g, x = x, y = y, a = sprite);
            traced!(call + 9, draw_tile(g, x, y, sprite));
            g.cycles += 39;
            if !grain {
                g.state.eggs += 1;
                g.cycles += 5;
            }
        }
        #[cfg(test)]
        {
            g.state.index = g.state.record + count;
            g.state.counter = count;
        }
        if !grain {
            g.cycles += 16;
        }
    }
    #[cfg(test)]
    {
        g.state.value = layout.original_bytes().len() as u8 - 11;
    }
    g.state.colour = SpriteColour::ALT_YELLOW;
    snapshot!(g, x = 0, y = 220);
    let position = traced!(7326, pixel_position(g, 0, 220));
    let released = g.state.duck.released();
    snapshot!(g, a = 19 + u8::from(released));
    let image = traced!(7337, select_sprite(g, 19 + u8::from(released)));
    traced!(7340, xor_sprite(g, position, image));
    g.cycles += 202 + u64::from(released);
    for (hen, [x, y]) in layout.starts.into_iter().enumerate() {
        g.state.set_hen(
            hen,
            Hen {
                col: x,
                row: y,
                ..g.state.hen(hen)
            },
        );
    }
    #[cfg(test)]
    {
        g.y = g.state.value + 10;
        g.a = g.state.hen(4).row;
        g.x = 5;
        g.c = true;
        g.nz(0);
    }
}
fn stamp(g: &mut Game, x: u8, y: u8, sprite: u8, #[cfg(test)] call: u16) {
    snapshot!(g, x = x, y = y);
    let position = traced!(call, pixel_position(g, x, y));
    snapshot!(g, a = sprite);
    let image = traced!(call + 5, select_sprite(g, sprite));
    traced!(call + 8, xor_sprite(g, position, image));
}

fn hud_digit(g: &mut Game, x: u8, digit: u8, #[cfg(test)] call: u16) {
    snapshot!(g, x = x, y = 231, a = digit);
    traced!(call, draw_digit(g, x, 231, digit));
}
fn draw_hud(g: &mut Game) {
    let player = g.state.player;
    g.state.colour = SpriteColour::MAGENTA;
    stamp(
        g,
        0,
        248,
        41,
        #[cfg(test)]
        7373,
    );
    stamp(
        g,
        27 + 34 * player,
        248,
        42,
        #[cfg(test)]
        7400,
    );
    g.cycles += 68 + 7 * u64::from(player + 1);
    let count = g.state.player_count;
    for i in 0..count {
        #[cfg(test)]
        {
            g.state.index = i;
        }
        traced!(7415, player_panel(g, i));
        g.cycles += 21;
    }
    #[cfg(test)]
    {
        g.state.index = count;
    }
    g.state.colour = SpriteColour::MAGENTA;
    stamp(
        g,
        0,
        232,
        43,
        #[cfg(test)]
        7434,
    );
    snapshot!(g, x = 27, y = 231);
    let position = traced!(7449, pixel_position(g, 27, 231));
    snapshot!(g, a = 32 + player);
    let image = traced!(7457, select_sprite(g, 32 + player));
    traced!(7460, xor_sprite(g, position, image));
    stamp(
        g,
        36,
        232,
        44,
        #[cfg(test)]
        7467,
    );
    g.cycles += 80;
    let level = g.state.level.wrapping_add(1);
    let hundreds = level / 100;
    #[cfg(test)]
    {
        g.state.work[..3].copy_from_slice(&[hundreds, level / 10 % 10, level % 10]);
    }
    g.cycles += 49 + 13 * u64::from(level / 10 + hundreds);
    if hundreds != 0 {
        hud_digit(
            g,
            59,
            hundreds,
            #[cfg(test)]
            7532,
        );
        g.cycles += 10;
    } else {
        g.cycles += 1;
    }
    hud_digit(
        g,
        64,
        level / 10 % 10,
        #[cfg(test)]
        7541,
    );
    hud_digit(
        g,
        69,
        level % 10,
        #[cfg(test)]
        7550,
    );
    stamp(
        g,
        78,
        232,
        45,
        #[cfg(test)]
        7557,
    );
    for i in 0..3 {
        hud_digit(
            g,
            102 + i * 5,
            g.state.bonus[usize::from(i)],
            #[cfg(test)]
            (7574 + 9 * u16::from(i)),
        );
    }
    hud_digit(
        g,
        117,
        0,
        #[cfg(test)]
        7601,
    );
    stamp(
        g,
        126,
        232,
        46,
        #[cfg(test)]
        7608,
    );
    let difficulty = g.state.difficulty / 2;
    g.state.timer[0] = 9 - difficulty.min(8);
    g.state.timer[1..].fill(0);
    hud_digit(
        g,
        145,
        g.state.timer[0],
        #[cfg(test)]
        7639,
    );
    hud_digit(
        g,
        150,
        0,
        #[cfg(test)]
        7650,
    );
    hud_digit(
        g,
        155,
        0,
        #[cfg(test)]
        7661,
    );
    g.cycles += 189 + if difficulty < 8 { 1 } else { 2 };
}

fn player_panel(g: &mut Game, player: u8) {
    let start = 27 + player * 34;
    #[cfg(test)]
    let record = player * 64;
    g.state.colour = SpriteColour::MAGENTA;
    for i in 0..6 {
        snapshot!(
            g,
            x = start + 1 + 5 * i,
            y = 247,
            a = g.state.records[usize::from(player)].score.digits[usize::from(i + 2)]
        );
        traced!(
            7713,
            draw_digit(
                g,
                start + 1 + 5 * i,
                247,
                g.state.records[usize::from(player)].score.digits[usize::from(i + 2)],
            )
        );
    }
    #[cfg(test)]
    {
        g.state
            .work
            .copy_from_slice(&[start, start + 31, record + 8, 0]);
    }
    g.state.colour = SpriteColour::ALT_YELLOW;
    snapshot!(g, x = player);
    let lives = g.state.lives(player);
    snapshot!(g, a = g.nz(lives));
    g.cycles += 317 + 7 * u64::from(player + 1);
    if lives == 0 {
        g.cycles += 1;
        return;
    }
    for i in 0..lives.min(8) {
        let x = start + 4 * i;
        #[cfg(test)]
        {
            g.state.work[1] = x;
        }
        stamp(
            g,
            x,
            238,
            47,
            #[cfg(test)]
            7755,
        );
        g.cycles += 45;
    }
    g.cycles += if lives < 8 { 2 } else { 3 };
    #[cfg(test)]
    g.nz(0);
}

pub(super) fn initialise_players(g: &mut Game) {
    g.state.reset_players();
    #[cfg(test)]
    {
        g.state.index = 255;
    }
    g.state.level = 0;
    for player in (0..4).rev() {
        g.state.player = player;
        g.state.records[usize::from(player)].score.digits.fill(0);
        traced!(11318, init_player(g));
    }
    traced!(11325, load_player(g));
    snapshot!(g, a = g.nz(26));
    g.emit(
        #[cfg(test)]
        11330,
        26,
    );
    g.cycles += 674;
}
pub(super) fn title_screen(g: &mut Game) {
    g.state.player_count = 4;
    g.state.active_players = 4;
    traced!(11488, initialise_players(g));
    traced!(11491, reset_state(g));
    g.cycles += 26;
}
pub(super) fn draw_title(g: &mut Game) {
    g.state.colour = SpriteColour::YELLOW;
    for (i, letter) in [48, 49, 50, 48, 51, 52, 53, 53, 54, 54]
        .into_iter()
        .enumerate()
    {
        snapshot!(
            g,
            x = 2 + 15 * i as u8 + if i >= 7 { 7 } else { 0 },
            y = 240,
            a = letter
        );
        traced!(
            11505 + 9 * i as u16,
            title_sprite(
                g,
                2 + 15 * i as u8 + if i >= 7 { 7 } else { 0 },
                240,
                letter,
            )
        );
    }
    g.cycles += 131;
}
pub(super) fn instructions(g: &mut Game) {
    draw_caption(
        g,
        #[cfg(test)]
        11594,
        Caption::Instructions,
    );
    g.cycles += 16;
}
fn title_sprite(g: &mut Game, x: u8, y: u8, sprite: u8) {
    #[cfg(test)]
    g.push(sprite);
    let position = traced!(11713, pixel_position(g, x, y));
    #[cfg(test)]
    {
        g.pop();
        g.a = sprite;
    }
    let image = traced!(11717, select_sprite(g, sprite));
    traced!(11720, xor_sprite(g, position, image));
    g.cycles += 31;
}
pub(super) fn award_life(g: &mut Game) {
    snapshot!(g, a = g.nz(g.state.extra_life));
    if !g.state.take_extra_life() {
        g.cycles += 11;
        return;
    }
    traced!(12126, draw_life(g));
    snapshot!(g, x = g.state.player);
    let lives = g.state.active_lives_mut();
    *lives = lives.wrapping_add(1);
    #[cfg(test)]
    g.nz(g.state.lives(g.state.player));
    g.cycles += 32;
}
pub(super) fn draw_life(g: &mut Game) {
    g.state.colour = SpriteColour::ALT_YELLOW;
    snapshot!(
        g,
        x = g.state.player,
        a = g.state.lives[usize::from(g.x)],
        c = g.a >= 9
    );
    let lives = g.state.lives(g.state.player);
    if lives >= 9 {
        #[cfg(test)]
        g.nz(g.a.wrapping_sub(9));
        g.cycles += 22;
        return;
    }
    stamp(
        g,
        4 * lives + g.state.score_x + 10,
        238,
        47,
        #[cfg(test)]
        12156,
    );
    g.cycles += 56;
}
