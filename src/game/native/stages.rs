//! Compose a playable layout and HUD from static spans and the active player’s surviving objects.

pub(super) const TIMER_X: u8 = 145;
pub(super) const BONUS_X: u8 = 102;
use super::super::assets::SpriteId;
use super::Caption;
use super::Game;
use super::Hen;
use super::LAYOUTS;
use super::drawing::{draw_caption, draw_tile, xor_sprite};
use super::pixel_position;
use super::round::{init_player, load_player, reset_state};
use super::scores::draw_digit;
use super::select_sprite;
use super::terrain::{probe, store_tile};
#[cfg(test)]
use super::trace_sites as sites;
use super::{Pickup, Tile};
use crate::game::state::SpriteColour;

/// Build terrain, items, actor starts and scoreboard for the selected layout.
pub(super) fn draw_level(g: &mut Game) {
    at_site!(
        g,
        sites::DRAW_LEVEL_SITE_EMIT,
        g.emit(super::super::mode2::CLEAR_GRAPHICS)
    );
    let timer_cost = initialise_timer(g);
    traced!(sites::DRAW_LEVEL_TO_DRAW_HUD, draw_hud(g, timer_cost));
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
    draw_terrain(g, Terrain::Platform, layout.platforms);
    draw_terrain(g, Terrain::Ladder, layout.ladders);
    if let Some(lift) = layout.lift {
        g.state.lift.x = lift * super::Board::TILE_SIZE;
        g.cycles += 27;
    } else {
        g.cycles += 7;
    }
    g.state.eggs = 0;
    g.cycles += 19;
    place_items(g, Pickup::Egg, &layout.eggs);
    place_items(g, Pickup::Grain, layout.grain);
    seed_actors(g, layout);
}

/// Orientation of a terrain span.
#[derive(Clone, Copy)]
enum Terrain {
    Platform,
    Ladder,
}

/// Stamp inclusive spans while retaining ladder intersections.
fn draw_terrain(g: &mut Game, terrain: Terrain, spans: &[[u8; 3]]) {
    g.state.colour = match terrain {
        Terrain::Platform => SpriteColour::GREEN,
        Terrain::Ladder => SpriteColour::MAGENTA,
    };
    for &[fixed, first, last] in spans {
        g.cycles += 41;
        for pos in first..=last {
            let (x, y) = if matches!(terrain, Terrain::Ladder) {
                (fixed, pos)
            } else {
                (pos, fixed)
            };
            snapshot!(g, x = x, y = y);
            if matches!(terrain, Terrain::Ladder) {
                let cell = at_site!(g, sites::DRAW_TERRAIN_SITE_PROBE, probe(g, x, y));
                g.cycles += 42;
                if let Some(sprite) = cell.terrain_sprite() {
                    // Erase the platform under a ladder before drawing it.
                    g.state.colour = SpriteColour::GREEN;
                    snapshot!(g, x = x);
                    traced!(sites::DRAW_LEVEL_TO_DRAW_TILE, draw_tile(g, x, y, sprite));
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
                traced!(
                    sites::DRAW_LEVEL_TO_STORE_TILE,
                    store_tile(g, x, y, cell.with_ladder())
                );
                snapshot!(g, a = 2, y = y);
            } else {
                snapshot!(g, a = 1);
                traced!(
                    sites::DRAW_LEVEL_TO_STORE_TILE_2,
                    store_tile(g, x, y, Tile::Platform)
                );
                g.cycles += 23;
            }
            snapshot!(g, x = x);
            traced!(
                sites::TERRAIN[usize::from(matches!(terrain, Terrain::Ladder))],
                draw_tile(
                    g,
                    x,
                    y,
                    if matches!(terrain, Terrain::Ladder) {
                        SpriteId::LADDER
                    } else {
                        SpriteId::PLATFORM
                    }
                )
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
    if matches!(terrain, Terrain::Platform) {
        g.cycles += 11;
    }
}

/// Omit previously collected items and count remaining eggs.
fn place_items(g: &mut Game, kind: Pickup, items: &[[u8; 2]]) {
    let grain = kind == Pickup::Grain;
    #[cfg(test)]
    let call = sites::ITEM[usize::from(grain)];
    let colour = kind.colour();
    let sprite = kind.sprite();
    #[cfg(test)]
    let count = items.len() as u8;
    g.state.colour = colour;
    for (item, &[x, y]) in items.iter().enumerate() {
        let has_next = item + 1 < items.len();
        let i = u8::try_from(item).unwrap();
        #[cfg(test)]
        {
            g.state.work[0] = x;
            g.state.work[1] = y;
        }
        g.cycles += 52 + u64::from(grain) + u64::from(has_next);
        if g.state.active_record().collected(kind, i) {
            g.cycles += 1;
            continue;
        }
        let tile = Tile::Item(kind, i);
        snapshot!(g, x = x, y = y, a = tile.byte());
        traced!(sites::ITEM[usize::from(grain)], store_tile(g, x, y, tile));
        snapshot!(g, x = x, y = y, a = sprite.code());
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

/// Load hen starting cells from layout data.
fn seed_actors(g: &mut Game, layout: &super::super::assets::Layout) {
    #[cfg(test)]
    {
        g.state.value = layout.original_bytes().len() as u8 - 11;
    }
    g.state.colour = SpriteColour::ALT_YELLOW;
    snapshot!(g, x = 0, y = 220);
    let position = traced!(
        sites::DRAW_LEVEL_TO_PIXEL_POSITION,
        pixel_position(g, 0, 220)
    );
    let released = g.state.duck.released();
    snapshot!(g, a = SpriteId::cage(released).code());
    let image = traced!(
        sites::DRAW_LEVEL_TO_SELECT_SPRITE,
        select_sprite(g, SpriteId::cage(released))
    );
    traced!(
        sites::DRAW_LEVEL_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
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

/// Draw one board image using the active ink.
fn stamp(g: &mut Game, x: u8, y: u8, sprite: SpriteId) {
    #[cfg(test)]
    let call = g.trace_site;
    snapshot!(g, x = x, y = y);
    let position = traced!(call, pixel_position(g, x, y));
    snapshot!(g, a = sprite.code());
    let image = traced!(call + 5, select_sprite(g, sprite));
    traced!(call + 8, xor_sprite(g, position, image, g.state.colour));
}

/// Draw one decimal position on the HUD.
fn hud_digit(g: &mut Game, x: u8, digit: u8) {
    #[cfg(test)]
    let call = g.trace_site;
    snapshot!(g, x = x, y = 231, a = digit);
    traced!(call, draw_digit(g, x, 231, digit));
}

/// Set initial hundreds from difficulty and return the branch cost.
fn initialise_timer(g: &mut Game) -> u64 {
    let difficulty = g.state.difficulty / 2;
    g.state.timer = [9 - difficulty.min(8), 0, 0];
    if difficulty < 8 { 1 } else { 2 }
}

/// Compose status labels, counters and player panels.
fn draw_hud(g: &mut Game, timer_cost: u64) {
    let player = g.state.player;
    g.state.colour = SpriteColour::MAGENTA;
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP,
        stamp(g, 0, 248, SpriteId::HUD[0])
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP_2,
        stamp(
            g,
            super::super::state::GameState::panel_origin(player),
            248,
            SpriteId::HUD[1]
        )
    );
    g.cycles += 68 + 7 * u64::from(player + 1);
    let count = g.state.player_count;
    for i in 0..count {
        #[cfg(test)]
        {
            g.state.index = i;
        }
        traced!(sites::DRAW_HUD_TO_PLAYER_PANEL, player_panel(g, i));
        g.cycles += 21;
    }
    #[cfg(test)]
    {
        g.state.index = count;
    }
    g.state.colour = SpriteColour::MAGENTA;
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP_3,
        stamp(g, 0, 232, SpriteId::HUD[2])
    );
    snapshot!(g, x = 27, y = 231);
    let position = traced!(
        sites::DRAW_HUD_TO_PIXEL_POSITION,
        pixel_position(g, 27, 231)
    );
    snapshot!(g, a = SpriteId::digit(1 + player).code());
    let image = traced!(
        sites::DRAW_HUD_TO_SELECT_SPRITE,
        select_sprite(g, SpriteId::digit(1 + player))
    );
    traced!(
        sites::DRAW_HUD_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP_4,
        stamp(g, 36, 232, SpriteId::HUD[3])
    );
    g.cycles += 80;
    draw_level_number(g);
    draw_bonus_and_timer(g, timer_cost);
}

/// Draw the wrapped level number with conditional hundreds.
fn draw_level_number(g: &mut Game) {
    let level = g.state.level_number();
    let hundreds = level / 100;
    #[cfg(test)]
    {
        g.state.work[..3].copy_from_slice(&[hundreds, level / 10 % 10, level % 10]);
    }
    g.cycles += 49 + 13 * u64::from(level / 10 + hundreds);
    if hundreds != 0 {
        at_site!(
            g,
            sites::DRAW_HUD_SITE_HUD_DIGIT,
            hud_digit(g, 59, hundreds)
        );
        g.cycles += 10;
    } else {
        g.cycles += 1;
    }
    at_site!(
        g,
        sites::DRAW_HUD_SITE_HUD_DIGIT_2,
        hud_digit(g, 64, level / 10 % 10)
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_HUD_DIGIT_3,
        hud_digit(g, 69, level % 10)
    );
}

/// Paint both three-digit counters with the timer setup cost.
fn draw_bonus_and_timer(g: &mut Game, timer_cost: u64) {
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP_5,
        stamp(g, 78, 232, SpriteId::HUD[4])
    );
    for i in 0..3 {
        at_site!(
            g,
            sites::BONUS_BASE + 9 * u16::from(i),
            hud_digit(g, BONUS_X + i * 5, g.state.bonus[usize::from(i)])
        );
    }
    at_site!(g, sites::DRAW_HUD_SITE_HUD_DIGIT_4, hud_digit(g, 117, 0));
    at_site!(
        g,
        sites::DRAW_HUD_SITE_STAMP_6,
        stamp(g, 126, 232, SpriteId::HUD[5])
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_HUD_DIGIT_5,
        hud_digit(g, TIMER_X, g.state.timer[0])
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_HUD_DIGIT_6,
        hud_digit(g, TIMER_X + 5, 0)
    );
    at_site!(
        g,
        sites::DRAW_HUD_SITE_HUD_DIGIT_7,
        hud_digit(g, TIMER_X + 10, 0)
    );
    g.cycles += 189 + timer_cost;
}

/// Render the selected player’s remaining lives and score.
fn player_panel(g: &mut Game, player: u8) {
    let start = super::super::state::GameState::panel_origin(player);
    #[cfg(test)]
    let record = player * 64;
    g.state.colour = SpriteColour::MAGENTA;
    let digits = g.state.records[super::super::state::GameState::player_slot(player)]
        .turn
        .score
        .digits;
    for (i, &digit) in (0_u8..).zip(&digits[2..]) {
        snapshot!(g, x = start + 1 + 5 * i, y = 247, a = digit);
        traced!(
            sites::PLAYER_PANEL_TO_DRAW_DIGIT,
            draw_digit(g, start + 1 + 5 * i, 247, digit,)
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
        at_site!(
            g,
            sites::PLAYER_PANEL_SITE_STAMP,
            stamp(g, x, 238, SpriteId::LIFE)
        );
        g.cycles += 45;
    }
    g.cycles += if lives < 8 { 2 } else { 3 };
    #[cfg(test)]
    g.nz(0);
}

/// Prepare turn records at level zero.
pub(super) fn initialise_players(g: &mut Game) {
    g.state.reset_players();
    #[cfg(test)]
    {
        g.state.index = 255;
    }
    g.state.level = 0;
    for player in (0..super::super::state::GameState::PLAYER_SLOTS).rev() {
        g.state.player = player;
        g.state.records[super::super::state::GameState::player_slot(player)]
            .turn
            .score
            .digits
            .fill(0);
        traced!(sites::INITIALISE_PLAYERS_TO_INIT_PLAYER, init_player(g));
    }
    traced!(sites::INITIALISE_PLAYERS_TO_LOAD_PLAYER, load_player(g));
    snapshot!(g, a = g.nz(26));
    at_site!(
        g,
        sites::INITIALISE_PLAYERS_SITE_EMIT,
        g.emit(super::super::mode2::RESET_WINDOWS)
    );
    g.cycles += 674;
}

/// Prepare attract-mode player state.
pub(super) fn title_screen(g: &mut Game) {
    g.state.player_count = super::super::state::GameState::PLAYER_SLOTS;
    g.state.active_players = super::super::state::GameState::PLAYER_SLOTS;
    traced!(
        sites::TITLE_SCREEN_TO_INITIALISE_PLAYERS,
        initialise_players(g)
    );
    traced!(sites::TITLE_SCREEN_TO_RESET_STATE, reset_state(g));
    g.cycles += 26;
}

/// Position title glyphs with the gap between words.
pub(super) fn draw_title(g: &mut Game) {
    g.state.colour = SpriteColour::YELLOW;
    for (i, letter) in (0_u8..).zip(SpriteId::TITLE) {
        snapshot!(
            g,
            x = 2 + 15 * i + if i >= 7 { 7 } else { 0 },
            y = 240,
            a = letter.code()
        );
        traced!(
            sites::TITLE_BASE + 9 * i as u16,
            title_sprite(g, 2 + 15 * i + if i >= 7 { 7 } else { 0 }, 240, letter,)
        );
    }
    g.cycles += 131;
}

/// Display start and redefinition prompts.
pub(super) fn instructions(g: &mut Game) {
    at_site!(
        g,
        sites::INSTRUCTIONS_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::Instructions)
    );
    g.cycles += 16;
}

/// Toggle a single title image at the supplied position.
fn title_sprite(g: &mut Game, x: u8, y: u8, sprite: SpriteId) {
    #[cfg(test)]
    g.push(sprite.code());
    let position = traced!(
        sites::TITLE_SPRITE_TO_PIXEL_POSITION,
        pixel_position(g, x, y)
    );
    #[cfg(test)]
    {
        g.pop();
        g.a = sprite.code();
    }
    let image = traced!(
        sites::TITLE_SPRITE_TO_SELECT_SPRITE,
        select_sprite(g, sprite)
    );
    traced!(
        sites::TITLE_SPRITE_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
    g.cycles += 31;
}

/// Consume a pending extra life and update its display.
pub(super) fn award_life(g: &mut Game) {
    snapshot!(g, a = g.nz(g.state.extra_life));
    if !g.state.take_extra_life() {
        g.cycles += 11;
        return;
    }
    traced!(sites::AWARD_LIFE_TO_DRAW_LIFE, draw_life(g));
    snapshot!(g, x = g.state.player);
    let lives = g.state.active_lives_mut();
    *lives = lives.wrapping_add(1);
    #[cfg(test)]
    g.nz(g.state.lives(g.state.player));
    g.cycles += 32;
}

/// Draw a life icon only within the panel capacity.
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
    at_site!(
        g,
        sites::DRAW_LIFE_SITE_STAMP,
        stamp(
            g,
            4 * lives + g.state.score_origin() + 10,
            238,
            SpriteId::LIFE
        )
    );
    g.cycles += 56;
}
