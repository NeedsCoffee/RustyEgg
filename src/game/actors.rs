// &2276. A descending player can contact the platform one row above
// the foot probe. The two sides have different edge and subpixel limits.
fn check_platform(g: &mut Game) {
    let dx = g.m[70];
    let left = dx >= 128;
    if dx == 0 {
        g.a = g.nz(0);
        g.c = false;
        g.cycles += 15;
        return;
    }
    g.cycles += if left { 6 } else { 8 };
    let edge = if left { 1 } else { 152 };
    let threshold = if left { 2 } else { 5 };
    for (value, limit, stop, blocked) in [
        (
            g.m[64],
            edge,
            if left {
                g.m[64] < edge
            } else {
                g.m[64] >= edge
            },
            true,
        ),
        (
            g.m[68],
            threshold,
            if left {
                g.m[68] >= threshold
            } else {
                g.m[68] < threshold
            },
            false,
        ),
        (g.m[71], 2, g.m[71] == 2, false),
    ] {
        g.cycles += 7;
        if stop {
            g.a = value;
            g.nz(value.wrapping_sub(limit));
            g.c = blocked;
            g.cycles += 9;
            return;
        }
    }
    let x = g.m[66].wrapping_add(if left { 255 } else { 1 });
    let height = g.m[69].wrapping_add(g.m[71]);
    let mut y = g.m[67];
    g.cycles += 20;
    if height < 8 {
        g.cycles += 1;
    } else if height < 136 {
        y = y.wrapping_add(1);
        g.cycles += 5;
    } else {
        y = y.wrapping_sub(1);
        g.cycles += 7;
    }
    g.a = height;
    g.x = x;
    g.y = y;
    g.invoke(if left { 8871 } else { 8934 }, read_tile);
    g.cycles += 6 + 4 + 8;
    g.nz(g.a.wrapping_sub(1));
    g.c = g.a == 1;
    if g.c {
        g.cycles += 1;
        return;
    }
    g.a = g.nz(g.m[71]);
    g.cycles += 5;
    if g.a < 128 {
        g.cycles += 1;
        return;
    }
    g.x = x;
    g.y = y.wrapping_add(1);
    g.invoke(if left { 8886 } else { 8949 }, read_tile);
    g.nz(g.a.wrapping_sub(1));
    g.c = g.a == 1;
    g.cycles += 13
        + 4
        + if g.c {
            1
        } else if left {
            3
        } else {
            0
        };
}

fn erase_pickup(g: &mut Game, grain: bool) {
    let address = if grain { 8983 } else { 8964 };
    g.push(g.x);
    g.a = 0;
    g.invoke(address, store_tile);
    g.m[127] = if grain { 8 } else { 2 };
    g.x = g.pop();
    g.a = if grain { 4 } else { 3 };
    g.invoke(address + 11, draw_tile);
    g.cycles += 38;
}
fn erase_item(g: &mut Game) {
    erase_pickup(g, false)
}
fn erase_grain(g: &mut Game) {
    erase_pickup(g, true)
}

fn draw_player(g: &mut Game) {
    g.cycles += 35;
    draw_character(g, 64, 9002);
}
fn draw_bird(g: &mut Game) {
    g.cycles += 39;
    g.a = g.a.wrapping_add(15);
    draw_character(g, 48, 9023);
}
fn draw_character(g: &mut Game, position: usize, call: u16) {
    g.m[127] = 32;
    g.invoke(call, sprite_descriptor);
    g.x = g.m[position];
    g.y = g.m[position + 1];
    g.invoke(call + 7, screen_address);
    g.invoke(call + 10, xor_sprite);
}

// &234b draws a hen. Its pecking frame extends eight pixels to the left.
fn draw_hen(g: &mut Game) {
    let index = usize::from(g.m[136]);
    let frame = g.m[1049 + index].wrapping_add(21);
    g.m[127] = 128;
    g.a = frame;
    g.push(frame);
    g.invoke(9050, sprite_descriptor);
    let peck = g.pop() >= 29;
    g.x = g.m[1024 + index].wrapping_sub(if peck { 8 } else { 0 });
    g.y = g.m[1029 + index];
    g.invoke(9071, screen_address);
    g.invoke(9074, xor_sprite);
    g.cycles += 25 + 21 + 18 + if peck { 6 } else { 1 };
}

fn animate_lift(g: &mut Game) {
    g.a = g.nz(g.m[85]);
    g.cycles += 11;
    if g.a == 0 {
        g.cycles += 1;
        return;
    }
    let second = g.m[91] != 0;
    let slot = 89 + usize::from(second);
    let y = g.m[slot].wrapping_add(2);
    let next = if y == 224 { 6 } else { y };
    g.m[127] = 2;
    for (height, call) in [(g.m[slot], 9098), (next, 9127)] {
        g.m[137] = height;
        g.a = 5;
        g.invoke(call, sprite_descriptor);
        g.x = g.m[88];
        g.y = height;
        g.invoke(call + 7, screen_address);
        g.invoke(call + 10, xor_sprite);
    }
    g.m[slot] = next;
    g.a = g.nz(!g.m[91]);
    g.m[91] = g.a;
    g.cycles += 8
        + 16
        + 12
        + 6
        + 17
        + 8
        + 12
        + 6
        + 5
        + 8
        + if second { 12 } else { 8 }
        + if y == 224 { 5 } else { 1 };
}

fn read_tile(g: &mut Game) {
    if g.y >= 25 || g.x >= 20 {
        g.cycles += if g.y >= 25 { 13 } else { 17 };
        g.c = true;
        g.a = g.nz(0);
        return;
    }
    g.invoke(9170, tile_index);
    g.cycles += 26 + u64::from(g.c);
    g.a = g.nz(g.m[1536 + usize::from(g.x) + 256 * usize::from(g.c)]);
}
fn store_tile(g: &mut Game) {
    g.invoke(9186, tile_index);
    g.cycles += 19 + u64::from(g.c);
    g.m[1536 + usize::from(g.x) + 256 * usize::from(g.c)] = g.a;
}
// &23ed
fn tile_index(g: &mut Game) {
    // Twenty cells per row. Keep the original intermediate carry for
    // negative coordinates, including the off-map probe at y = 255.
    let row = ((g.y << 2).wrapping_add(g.y)).wrapping_add((g.y >> 6) & 1);
    let offset = row << 2;
    let high = row & 64 != 0;
    let (index, crossed) = g.x.overflowing_add(offset);
    g.m[142] = offset;
    g.push(g.a);
    g.push(u8::from(high) | (u8::from(offset == 0) << 1) | (offset & 128));
    g.sp = g.sp.wrapping_add(2);
    g.c = high || crossed;
    g.x = index;
    g.nz(g.a);
    g.cycles += 50 + u64::from(crossed);
}
// Every eighth update moves the duck. The halfway slot advances the
// countdown, and the remaining slots rotate through the hens.
fn update_birds(g: &mut Game) {
    g.m[56] = g.m[56].wrapping_add(1);
    match g.m[56] {
        8 => {
            g.cycles += 20;
            g.m[56] = 0;
            move_duck(g);
        }
        4 => {
            g.cycles += 20;
            g.c = true;
            advance_clock(g);
        }
        slot => {
            g.cycles += 21;
            g.a = slot;
            let next = g.m[54].wrapping_sub(1);
            let index = if next >= 128 { g.m[55] } else { next };
            g.m[54] = index;
            g.x = index;
            g.cycles += if next >= 128 { 21 } else { 16 };
            if index >= g.m[87] {
                g.nz(index.wrapping_sub(g.m[87]));
                g.c = true;
                g.cycles += 6;
                return;
            }
            g.m[136] = index;
            g.cycles += 1;
            move_hen(g, usize::from(index));
        }
    }
}

fn move_duck(g: &mut Game) {
    let mut facing = g.m[52] & 2;
    g.cycles += 13;
    if g.m[53] == 0 {
        g.cycles += 1;
    } else {
        let right = g.m[48].wrapping_add(4) < g.m[64];
        let up = g.m[65].wrapping_add(4) >= g.m[49];
        facing = if right { 0 } else { 2 };
        g.cycles += if right { 32 } else { 30 };
        g.cycles += if up { 27 } else { 25 };
        for (axis, positive) in [(50, right), (51, up)] {
            let speed = g.m[axis] as i8;
            let proposed = speed.wrapping_add(if positive { 1 } else { -1 });
            if (-5..=5).contains(&proposed) {
                g.m[axis] = proposed as u8;
                g.cycles += 1;
            } else {
                g.cycles += 5;
            }
        }
        for (axis, bounce) in [
            (51, g.m[49].wrapping_add(g.m[51]) < 40),
            (50, g.m[48].wrapping_add(g.m[50]) >= 144),
        ] {
            if bounce {
                g.m[axis] = g.m[axis].wrapping_neg();
                g.cycles += 25;
            } else {
                g.cycles += 13;
            }
        }
    }
    g.m[139] = facing;
    g.a = g.m[52];
    g.invoke(9368, draw_bird);
    g.m[48] = g.m[48].wrapping_add(g.m[50]);
    g.m[49] = g.m[49].wrapping_add(g.m[51]);
    g.m[52] = facing | ((g.m[52] & 1) ^ 1);
    g.a = g.m[52];
    g.invoke(9395, draw_bird);
    g.cycles += 56;
}

fn probe(g: &mut Game, call: u16, x: u8, y: u8) -> u8 {
    g.x = x;
    g.y = y;
    g.invoke(call, read_tile);
    g.a
}

// Counting set bits originally shifted until zero, even for an empty mask.
fn direction_count(g: &mut Game, call: u16, mask: u8) -> u32 {
    g.call(call);
    g.sp = g.sp.wrapping_add(2);
    let count = mask.count_ones();
    let bits = (8 - mask.leading_zeros()).max(1);
    g.cycles += 10 + u64::from(bits * 10 + count);
    g.c = true;
    count
}

fn choose_direction(g: &mut Game, i: usize) {
    let x = g.m[1034 + i];
    let y = g.m[1039 + i];
    g.m[139] = x;
    g.m[140] = y;
    let mut mask = 0;
    for (call, dx, dy, tile, bit, hit, miss) in [
        (9451, -1, -1, 1, 1, 3, 1),
        (9466, 1, -1, 1, 2, 8, 2),
        (9484, 0, -1, 2, 8, 8, 1),
        (9503, 0, 2, 2, 4, 8, 1),
    ] {
        if probe(
            g,
            call,
            x.wrapping_add_signed(dx),
            y.wrapping_add_signed(dy),
        ) & tile
            != 0
        {
            mask |= bit;
            g.cycles += hit;
        } else {
            g.cycles += miss;
        }
    }
    g.cycles += 35 + 4 + 16 + 4 + 14 + 4 + 16 + 4 + 6 + 4;
    if direction_count(g, 9516, mask) == 1 {
        g.cycles += 14;
    } else {
        let previous = g.m[1054 + i];
        mask &= if previous < 4 {
            previous ^ 252
        } else {
            previous ^ 243
        };
        g.cycles += 1 + 11 + if previous < 4 { 5 } else { 3 } + 12 + 4;
        if direction_count(g, 9553, mask) == 1 {
            g.cycles += 14;
        } else {
            g.m[142] = mask;
            g.cycles += 7;
            loop {
                g.invoke(9574, random_byte);
                let choice = g.m[102] & mask;
                g.cycles += 25;
                if direction_count(g, 9583, choice) == 1 {
                    mask = choice;
                    g.cycles += 11;
                    break;
                }
                g.cycles += 1;
            }
        }
    }
    g.m[141] = mask;
    g.m[1054 + i] = mask;
    g.cycles += 11;
    if mask & 3 == 0 {
        g.cycles += 1;
        return;
    }
    let left = mask & 1 != 0;
    g.cycles += if left { 21 } else { 19 };
    let tile = if left {
        probe(g, 9615, x.wrapping_sub(1), y)
    } else {
        probe(g, 9626, x.wrapping_add(1), y)
    };
    if tile & 8 != 0 {
        g.m[1044 + i] = 2;
        g.cycles += 17;
    } else {
        g.cycles += 5;
    }
}

fn move_hen(g: &mut Game, i: usize) {
    let phase = g.m[1044 + i];
    g.cycles += 11;
    match phase {
        0 => {
            g.cycles += 4;
            choose_direction(g, i);
        }
        1 => g.cycles += 3,
        4 => {
            g.cycles += 6 + 4 + 27 + 9 + 7;
            let left = g.m[1054 + i] & 1 != 0;
            let x = g.m[1034 + i].wrapping_add_signed(if left { -1 } else { 1 });
            let y = g.m[1039 + i];
            g.m[139] = g.m[1034 + i];
            g.m[140] = y;
            g.m[141] = x;
            g.cycles += if left { 1 } else { 4 };
            let cell = probe(g, 9684, x, y);
            g.m[137] = cell;
            if cell & 8 != 0 {
                let grain = 1312 + usize::from((cell >> 4).wrapping_add(g.m[78]));
                g.m[grain] = g.m[grain].wrapping_sub(1);
                g.x = x;
                g.y = y;
                g.invoke(9710, erase_grain);
                g.cycles += 37;
            } else {
                g.cycles += 1;
            }
        }
        _ => g.cycles += 11,
    }
    g.invoke(9713, draw_hen);
    let direction = g.m[1054 + i];
    let phase = g.m[1044 + i];
    g.cycles += 6 + 11 + 6;
    if phase < 2 {
        let (axis, step, pose, cost) = match direction {
            1 => (1024, -1, 2, 9),
            2 => (1024, 1, 0, 13),
            4 => (1029, 1, 4, 17),
            _ => (1029, -1, 4, 16),
        };
        g.m[axis + i] = g.m[axis + i].wrapping_add_signed(step * 4);
        if phase != 0 {
            g.m[axis + 10 + i] = g.m[axis + 10 + i].wrapping_add_signed(step);
        }
        g.m[1044 + i] = phase ^ 1;
        g.m[1049 + i] = pose + (phase ^ 1);
        g.cycles += cost + 19 + if phase == 0 { 1 } else { 7 } + 5 + 33;
        g.invoke(9843, draw_hen);
    } else {
        let next = (phase << 1) & 31;
        g.m[1044 + i] = next;
        g.m[1049 + i] =
            6 * u8::from(next != 0) + 2 * u8::from(direction == 1) + u8::from(next == 8);
        g.cycles += 2
            + 15
            + if next == 0 { 1 } else { 2 }
            + 8
            + if direction == 1 { 4 } else { 1 }
            + 8
            + if next == 8 { 4 } else { 1 }
            + 11;
        g.invoke(9883, draw_hen);
    }
}
// Draw each old digit, propagate the decimal borrow, then draw its replacement.
fn countdown(g: &mut Game, bonus: bool) {
    let (start, x, call, draw) = if bonus {
        (58, 102, 9954, 10022)
    } else {
        (29, 145, 9902, 10003)
    };
    g.cycles += 5;
    for i in (0..3).rev() {
        g.m[136] = i as u8;
        let value = g.m[start + i].wrapping_sub(1);
        let borrow = value >= 128;
        for pass in 0..2 {
            g.call(call + pass * 14);
            g.a = g.m[start + i];
            g.x = x + 5 * i as u8;
            g.y = 231;
            g.invoke(draw, draw_digit);
            g.sp = g.sp.wrapping_add(2);
            if pass == 0 {
                g.push(u8::from(g.c) | (u8::from(value == 0) << 1) | (value & 128));
                g.m[start + i] = if borrow { 9 } else { value };
            }
        }
        g.pop();
        g.m[136] = (i as u8).wrapping_sub(1);
        g.cycles += 2 * (6 + 34) + 14 + 11;
        if !borrow {
            g.cycles += 1;
            break;
        }
        g.cycles += 7;
    }
    g.a = g.nz(g.m[start] + g.m[start + 1] + g.m[start + 2]);
    g.c = false;
    g.cycles += 13;
}

fn advance_clock(g: &mut Game) {
    g.m[127] = 8;
    g.a = g.m[28];
    g.cycles += 10;
    if g.a != 0 {
        g.m[28] = g.nz(g.a - 1);
        g.cycles += 11;
        return;
    }
    g.cycles += 1;
    countdown(g, false);
    if g.a == 0 {
        g.m[79] = g.nz(g.m[79].wrapping_add(1));
        g.cycles += 11;
        return;
    }
    g.cycles += 6;
    g.a = g.nz(g.m[31]);
    if g.a != 0 {
        g.c = g.a >= 5;
        g.nz(g.a.wrapping_sub(5));
        g.cycles += 4;
        if g.a != 5 {
            g.cycles += 6;
            return;
        }
    }
    g.cycles += 6;
    g.a = g.nz(g.m[61]);
    if g.a == 0 {
        g.cycles += 1;
        decrement_bonus(g);
    } else {
        g.cycles += 6;
    }
}
fn decrement_bonus(g: &mut Game) {
    countdown(g, true);
    if g.a == 0 {
        g.m[61] = g.nz(g.m[61].wrapping_add(1));
        g.cycles += 5;
    } else {
        g.cycles += 2;
    }
    g.cycles += 6;
}
fn collisions(g: &mut Game) {
    let hens = g.m[87];
    g.cycles += if hens == 0 { 6 } else { 10 };
    for index in 0..hens {
        g.x = index;
        let i = usize::from(index);
        let dx = g.m[1024 + i].wrapping_sub(g.m[64]).wrapping_add(5);
        g.cycles += 20 + 13 + u64::from(index + 1 < hens);
        if dx < 11 {
            let y = g.m[1029 + i];
            let dy = y
                .wrapping_sub(1 + u8::from(y == 0))
                .wrapping_sub(g.m[65])
                .wrapping_add(14);
            g.cycles += 19;
            if dy < 29 {
                g.m[79] = g.m[79].wrapping_add(1);
                g.cycles += 5;
            } else {
                g.cycles += 1;
            }
        } else {
            g.cycles += 1;
        }
    }
    if hens != 0 {
        g.m[138] = hens;
        g.c = true;
    }
    g.a = g.nz(g.m[53]);
    g.cycles += 11;
    if g.a == 0 {
        g.cycles += 1;
        return;
    }
    let y = g.m[49];
    for (distance, width, cost) in [
        (g.m[48].wrapping_add(9).wrapping_sub(g.m[64]), 11, 20),
        (
            y.wrapping_sub(5 + u8::from(y < 5))
                .wrapping_sub(g.m[65])
                .wrapping_add(14),
            29,
            18,
        ),
    ] {
        g.cycles += cost;
        g.a = distance;
        g.c = distance >= width;
        g.nz(distance.wrapping_sub(width));
        if g.c {
            g.cycles += 1;
            return;
        }
    }
    g.m[79] = g.nz(g.m[79].wrapping_add(1));
    g.cycles += 5;
}
