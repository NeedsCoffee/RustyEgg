// The level stream starts with five counts, followed by spans, pickups
// and five pairs of hen coordinates. Each indirect read charges an extra
// cycle when the offset crosses a 256-byte boundary.
struct LevelStream {
    base: usize,
    offset: u8,
}
impl LevelStream {
    fn next(&mut self, g: &mut Game) -> u8 {
        let index = self.base + usize::from(self.offset);
        g.cycles += u64::from(index >> 8 != self.base >> 8);
        self.offset += 1;
        g.m[index]
    }
}

fn draw_level(g: &mut Game) {
    g.a = 16;
    g.invoke(6967, Game::display_byte);
    g.invoke(6970, draw_hud);
    let entry = 3264 + usize::from(g.m[92]) * 2;
    g.m.copy_within(entry..entry + 2, 81);
    let mut stream = LevelStream {
        base: g.ptr(81),
        offset: 0,
    };
    for field in 83..88 {
        g.m[field] = stream.next(g);
    }
    g.m[1536..2048].fill(0);
    g.cycles += 8 + 6 + 77 + 256 * 15 - 1 + 14;
    for ladder in [false, true] {
        g.m[127] = if ladder { 8 } else { 10 };
        let spans = g.m[if ladder { 84 } else { 83 }];
        for _ in 0..spans {
            let fixed = stream.next(g);
            let first = stream.next(g);
            let last = stream.next(g);
            g.cycles += 41;
            for pos in first..=last {
                let (x, y) = if ladder { (fixed, pos) } else { (pos, fixed) };
                g.x = x;
                g.y = y;
                if ladder {
                    g.invoke(7116, read_tile);
                    g.cycles += 12 + 2 + 14 + 14;
                    if g.a != 0 {
                        // Erase the platform under a ladder before drawing it.
                        g.m[127] = 10;
                        g.x = x;
                        g.invoke(7127, draw_tile);
                        g.m[127] = 8;
                        g.a = 1;
                        g.cycles += 14 + 7;
                    } else {
                        g.cycles += 1;
                    }
                    g.a |= 2;
                    g.x = x;
                    g.y = y;
                    g.invoke(7142, store_tile);
                    g.a = 2;
                    g.y = y;
                } else {
                    g.a = 1;
                    g.invoke(7064, store_tile);
                    g.cycles += 14 + 9;
                }
                g.x = x;
                g.invoke(if ladder { 7151 } else { 7069 }, draw_tile);
                g.cycles += 12 + u64::from(pos != last);
            }
            g.m[141] = 255;
            g.cycles += 8;
        }
        g.cycles -= 1;
        if !ladder {
            g.cycles += 11;
        }
    }
    if g.m[85] != 0 {
        g.m[88] = stream.next(g) << 3;
        g.cycles += 27;
    } else {
        g.cycles += 7;
    }
    g.m[57] = 0;
    g.cycles += 19;
    for grain in [false, true] {
        let (count, colour, sprite, table, call) = if grain {
            (g.m[86], 8, 4, 1312, 7296)
        } else {
            (12, 2, 3, 1296, 7227)
        };
        g.m[127] = colour;
        for i in 0..count {
            let x = stream.next(g);
            let y = stream.next(g);
            g.m[139] = x;
            g.m[140] = y;
            let slot = g.m[78] + i;
            g.cycles += 35 + 17 + u64::from(grain) + u64::from(i + 1 < count);
            if g.m[table + usize::from(slot)] != 0 {
                g.cycles += 1;
                continue;
            }
            g.x = x;
            g.y = y;
            g.a = (i << 4) | if grain { 8 } else { 4 };
            g.invoke(if grain { 7296 } else { 7227 }, store_tile);
            g.x = x;
            g.y = y;
            g.a = sprite;
            g.invoke(call + 9, draw_tile);
            g.cycles += 25 + 14;
            if !grain {
                g.m[57] += 1;
                g.cycles += 5;
            }
        }
        g.m[136] = g.m[78] + count;
        g.m[138] = count;
        if !grain {
            g.cycles += 16;
        }
    }
    g.m[137] = stream.offset - 1;
    g.m[127] = 32;
    g.x = 0;
    g.y = 220;
    g.invoke(7326, screen_address);
    let released = g.m[53] != 0;
    g.a = 19 + u8::from(released);
    g.invoke(7337, sprite_descriptor);
    g.invoke(7340, xor_sprite);
    g.cycles += 15 + 8 + u64::from(released) + 8 + 6 + 5 + 5 * 31 - 1 + 6;
    for hen in 0..5 {
        g.m[1034 + hen] = stream.next(g);
        g.m[1039 + hen] = stream.next(g);
    }
    g.y = stream.offset - 1;
    g.a = g.m[1043];
    g.x = 5;
    g.c = true;
    g.nz(0);
}
fn stamp(g: &mut Game, x: u8, y: u8, sprite: u8, call: u16) {
    g.x = x;
    g.y = y;
    g.invoke(call, screen_address);
    g.a = sprite;
    g.invoke(call + 5, sprite_descriptor);
    g.invoke(call + 8, xor_sprite);
}

fn hud_digit(g: &mut Game, x: u8, digit: u8, call: u16) {
    g.x = x;
    g.y = 231;
    g.a = digit;
    g.invoke(call, draw_digit);
}
fn draw_hud(g: &mut Game) {
    let player = g.m[PLAYER];
    g.m[127] = 8;
    stamp(g, 0, 248, 41, 7373);
    stamp(g, 27 + 34 * player, 248, 42, 7400);
    g.cycles += 29 + 7 + 7 * u64::from(player + 1) - 1 + 28 + 5;
    let count = g.m[94];
    for i in 0..count {
        g.m[136] = i;
        g.invoke(7415, player_panel);
        g.cycles += 21;
    }
    g.m[136] = count;
    g.m[127] = 8;
    stamp(g, 0, 232, 43, 7434);
    g.x = 27;
    g.y = 231;
    g.invoke(7449, screen_address);
    g.a = 32 + player;
    g.invoke(7457, sprite_descriptor);
    g.invoke(7460, xor_sprite);
    stamp(g, 36, 232, 44, 7467);
    g.cycles += 29 - 2 + 29 + 24;
    let level = g.m[LEVEL].wrapping_add(1);
    let hundreds = level / 100;
    g.m[139..142].copy_from_slice(&[hundreds, level / 10 % 10, level % 10]);
    g.cycles += 21 + 5 + 7 + 5 + 11 + 13 * u64::from(level / 10 + hundreds);
    if hundreds != 0 {
        hud_digit(g, 59, hundreds, 7532);
        g.cycles += 10;
    } else {
        g.cycles += 1;
    }
    hud_digit(g, 64, level / 10 % 10, 7541);
    hud_digit(g, 69, level % 10, 7550);
    stamp(g, 78, 232, 45, 7557);
    for i in 0..3 {
        hud_digit(
            g,
            102 + i * 5,
            g.m[58 + usize::from(i)],
            7574 + 9 * u16::from(i),
        );
    }
    hud_digit(g, 117, 0, 7601);
    stamp(g, 126, 232, 46, 7608);
    let difficulty = g.m[77] / 2;
    g.m[29] = 9 - difficulty.min(8);
    g.m[30..32].fill(0);
    hud_digit(g, 145, g.m[29], 7639);
    hud_digit(g, 150, 0, 7650);
    hud_digit(g, 155, 0, 7661);
    g.cycles += 26 + 24 + 39 + 12 + 24 + 9 + if difficulty < 8 { 1 } else { 2 } + 19 + 15 + 15 + 6;
}

fn player_panel(g: &mut Game) {
    let player = g.m[136];
    let start = 27 + player * 34;
    let record = player * 64;
    g.m[127] = 8;
    for i in 0..6 {
        g.x = start + 1 + 5 * i;
        g.y = 247;
        g.a = g.m[PLAYERS + usize::from(record + i + 2)];
        g.invoke(7713, draw_digit);
    }
    g.m[139..143].copy_from_slice(&[start, start + 31, record + 8, 0]);
    g.m[127] = 32;
    g.x = player;
    let lives = g.m[32 + usize::from(player)];
    g.a = g.nz(lives);
    g.cycles += 4 + 7 * u64::from(player + 1) - 1 + 49 + 6 * 41 - 1 + 14 + 6;
    if lives == 0 {
        g.cycles += 1;
        return;
    }
    for i in 0..lives.min(8) {
        let x = start + 4 * i;
        g.m[140] = x;
        stamp(g, x, 238, 47, 7755);
        g.cycles += 45;
    }
    g.cycles += if lives < 8 { 2 } else { 3 };
    g.nz(0);
}

fn initialise_players(g: &mut Game) {
    g.m[32..36].fill(5);
    g.m[36..40].fill(0);
    g.m[136] = 255;
    g.m[80] = 0;
    for player in (0..4).rev() {
        g.m[PLAYER] = player;
        g.m[PLAYERS + 64 * usize::from(player)..][..8].fill(0);
        g.invoke(11318, init_player);
    }
    g.invoke(11325, load_player);
    g.a = g.nz(26);
    g.invoke(11330, Game::display_byte);
    g.cycles += 2 + 4 * 17 - 1 + 5 + 4 * (20 + 8 * 12 - 1 + 11) - 1 + 10 + 4 * 17 - 1 + 6 + 8 + 6;
}
fn title_screen(g: &mut Game) {
    g.m[94] = 4;
    g.m[95] = 4;
    g.invoke(11488, initialise_players);
    g.invoke(11491, reset_state);
    g.cycles += 26;
}
fn draw_title(g: &mut Game) {
    g.m[127] = 2;
    for (i, letter) in [48, 49, 50, 48, 51, 52, 53, 53, 54, 54]
        .into_iter()
        .enumerate()
    {
        g.x = 2 + 15 * i as u8 + if i >= 7 { 7 } else { 0 };
        g.y = 240;
        g.a = letter;
        g.invoke(11505 + 9 * i as u16, title_sprite);
    }
    g.cycles += 17 + 9 * 12 + 6;
}
fn instructions(g: &mut Game) {
    text_at(g, 11594, 0x2d4c);
    g.cycles += 16;
}
fn title_sprite(g: &mut Game) {
    g.push(g.a);
    g.invoke(11713, screen_address);
    g.a = g.pop();
    g.invoke(11717, sprite_descriptor);
    g.invoke(11720, xor_sprite);
    g.cycles += 31;
}
fn award_life(g: &mut Game) {
    g.a = g.nz(g.m[62]);
    if g.a == 0 {
        g.cycles += 11;
        return;
    }
    g.m[62] = 0;
    g.invoke(12126, draw_life);
    g.x = g.m[PLAYER];
    let slot = 32 + usize::from(g.x);
    g.m[slot] = g.nz(g.m[slot].wrapping_add(1));
    g.cycles += 32;
}
fn draw_life(g: &mut Game) {
    g.m[127] = 32;
    g.x = g.m[PLAYER];
    g.a = g.m[32 + usize::from(g.x)];
    g.c = g.a >= 9;
    if g.c {
        g.nz(g.a.wrapping_sub(9));
        g.cycles += 22;
        return;
    }
    stamp(g, 4 * g.a + g.m[63] + 10, 238, 47, 12156);
    g.cycles += 56;
}
