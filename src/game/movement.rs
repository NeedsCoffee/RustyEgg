const WALK: u8 = 0;
const CLIMB: u8 = 1;
const JUMP: u8 = 2;
const FALL: u8 = 3;
const RIDE: u8 = 4;
const DX: usize = 70;
const DY: usize = 71;
const ACTION: usize = 73;
const AGE: usize = 74;
const DRIFT: usize = 75;
const FACING: usize = 76;

// Positions and deltas wrap like the BBC's bytes. Cycles drive the frame
// clock and sound offsets, including branches that cross a page boundary.
fn move_player(g: &mut Game) -> u16 {
    let keys = g.m[96];
    g.m[DX] = (keys & 1).wrapping_sub((keys >> 1) & 1);
    g.m[DY] = ((keys >> 3) & 1).wrapping_sub((keys >> 2) & 1) << 1;
    let action = g.m[ACTION];
    g.cycles += 41
        + 4 * u64::from((keys & 15).count_ones())
        + match action {
            WALK => 1,
            CLIMB => 10,
            JUMP => 7,
            FALL => 15,
            _ => 16,
        };
    match action {
        JUMP => jump(g),
        FALL => fall(g),
        _ if keys & 16 != 0 => {
            g.m[AGE] = 0;
            g.m[ACTION] = JUMP;
            g.m[DRIFT] = g.m[DX];
            g.cycles += 10 + 18 + 3;
            face_travel(g);
            jump(g);
        }
        _ => {
            g.cycles += 8;
            match action {
                WALK => walk(g),
                CLIMB => climb(g),
                _ => ride(g),
            }
        }
    }
    advance_player(g);
    check_pickup(g)
}
fn face_travel(g: &mut Game) {
    if g.m[DX] != 0 {
        g.m[FACING] = g.m[DX];
        g.cycles += 3;
    } else {
        g.cycles += 1;
    }
}

fn player_tile(g: &mut Game, call: u16, dy: i8) -> u8 {
    probe(g, call, g.m[66], g.m[67].wrapping_add_signed(dy))
}

fn walk(g: &mut Game) {
    g.cycles += 5;
    let ladder = if g.m[DY] == 0 {
        g.cycles += 1;
        false
    } else if g.m[68] != 3 {
        g.cycles += 8;
        false
    } else if g.m[DY] >= 128 {
        g.cycles += 7 + 6 + 14 + 4;
        let found = player_tile(g, 7880, -1) & 2 != 0;
        g.cycles += u64::from(!found);
        found
    } else {
        let found = player_tile(g, 7866, 2) & 2 != 0;
        g.cycles += 7 + 5 + 16 + 4 + if found { 3 } else { 1 };
        found
    };
    if ladder {
        g.m[DX] = 0;
        g.m[ACTION] = CLIMB;
        g.cycles += 13;
    } else {
        g.m[DY] = 0;
        let offset = g.m[68].wrapping_add(g.m[DX]);
        let mut x = g.m[66];
        g.cycles += 20 + 4 + 11 + 4;
        if offset >= 128 {
            x = x.wrapping_sub(1);
            g.cycles += 2;
        } else {
            g.cycles += 1;
        }
        if offset.wrapping_sub(8) < 128 {
            x = x.wrapping_add(1);
            g.cycles += 2;
        } else {
            g.cycles += 1;
        }
        if probe(g, 7922, x, g.m[67].wrapping_sub(1)) & 1 == 0 {
            let right = offset & 7 < 4;
            g.m[DRIFT] = if right { 1 } else { 255 };
            g.m[AGE] = u8::from(right);
            g.m[ACTION] = FALL;
            g.cycles += 18 + 11 + if right { 4 } else { 1 };
        } else {
            g.cycles += 2;
        }
        stop_at_wall(g, 7954);
    }
    g.cycles += 8;
    face_travel(g);
}

fn stop_at_wall(g: &mut Game, call: u16) {
    g.invoke(call, check_platform);
    if g.c {
        g.m[DX] = 0;
        g.cycles += 13;
    } else {
        g.cycles += 9;
    }
}
fn climb(g: &mut Game) {
    g.cycles += 5 + 8;
    if g.m[DX] == 0 {
        g.cycles += 1;
    } else if g.m[69] != 0 {
        g.cycles += 6;
    } else {
        g.cycles += 5 + 14 + 4;
        if player_tile(g, 7994, -1) & 1 != 0 {
            g.m[DY] = 0;
            g.m[ACTION] = WALK;
            g.m[FACING] = 0;
            g.cycles += 13;
            return;
        }
        g.cycles += 1;
    }
    g.m[DX] = 0;
    g.m[FACING] = 0;
    g.cycles += 10;
    if g.m[DY] == 0 {
        g.cycles += 1;
        return;
    }
    if g.m[69] != 0 {
        g.cycles += 6;
        return;
    }
    let down = g.m[DY] >= 128;
    g.cycles += 5 + 5 + 4 + if down { 15 } else { 16 };
    let tile = if down {
        player_tile(g, 8051, -1)
    } else {
        player_tile(g, 8034, 2)
    };
    if tile & 2 == 0 {
        g.m[DY] = 0;
        g.cycles += if down { 3 } else { 6 };
    } else {
        g.cycles += 1;
    }
}

fn grab_ladder(g: &mut Game) -> bool {
    g.cycles += 12;
    if g.m[68].wrapping_add(g.m[DX]) != 3 {
        g.cycles += 2;
        return false;
    }
    g.cycles += 5;
    if g.m[137] == 0 {
        g.cycles += 2;
        return false;
    }
    let down = g.m[137] >= 128;
    if down {
        g.cycles += 3 + 12 + 4;
        if player_tile(g, 8179, 0) & 2 == 0 {
            g.cycles += 2;
            return false;
        }
        g.cycles += 14 + 4;
        if player_tile(g, 8191, 1) & 2 == 0 {
            g.cycles += 1;
            return false;
        }
    } else {
        g.cycles += 2 + 14 + 4;
        if player_tile(g, 8131, 1) & 2 != 0 {
            g.cycles += 1;
        } else {
            let high = g.m[69] >= 4;
            g.cycles += 15 + if high { 2 } else { 1 } + 6 + 4;
            if player_tile(g, 8150, 1 + i8::from(high)) & 2 == 0 {
                g.cycles += 2;
                return false;
            }
        }
    }
    g.m[ACTION] = CLIMB;
    g.cycles += 17;
    if g.m[69].wrapping_add(g.m[DY]) & 1 != 0 {
        g.m[DY] = g.m[DY].wrapping_add_signed(if down { -1 } else { 1 });
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
    true
}

fn land(g: &mut Game, jumping: bool) {
    let h = g.m[DY].wrapping_add(g.m[69]);
    g.cycles += 10;
    let floor = if h == 0 {
        g.cycles += 1 + 14 + 4;
        player_tile(g, if jumping { 8256 } else { 8498 }, -1)
    } else if h >= 128 {
        g.cycles += 2 + 14 + 4;
        player_tile(g, if jumping { 8230 } else { 8472 }, -1)
    } else {
        g.cycles += 3;
        if !jumping {
            return;
        }
        g.cycles += 4;
        if h != 8 {
            g.cycles += 1;
            return;
        }
        g.cycles += 12 + 4;
        player_tile(g, 8278, 0)
    };
    if floor & 1 == 0 {
        g.cycles += 1;
        return;
    }
    g.m[ACTION] = WALK;
    if h >= 128 {
        g.m[DY] = g.m[69].wrapping_neg();
        g.cycles += 18;
    } else {
        g.cycles += if jumping { 8 } else { 5 };
    }
}

fn over_lift(g: &mut Game, jumping: bool) -> bool {
    let left = g.m[88].wrapping_sub(1);
    g.cycles += 12;
    if left >= g.m[64] {
        g.cycles += 1;
        return false;
    }
    let over = left.wrapping_add(10) >= g.m[64];
    g.cycles += 7 + u64::from(over != jumping);
    over
}
fn board_lift(g: &mut Game) -> bool {
    g.cycles += 5;
    if g.m[85] == 0 {
        g.cycles += 1;
        return false;
    }
    if !over_lift(g, true) {
        return false;
    }
    let feet = g.m[65].wrapping_sub(17);
    let target = feet
        .wrapping_sub(2 + u8::from(g.m[65] < 17))
        .wrapping_add(g.m[DY]);
    g.m[139] = feet;
    g.m[140] = target;
    for (slot, charge) in [(89, 28), (90, 8)] {
        let y = g.m[slot];
        g.cycles += charge;
        if y == feet {
            g.cycles += 1;
        } else if y > feet {
            g.cycles += 3;
            continue;
        } else {
            g.cycles += 7;
            if y < target {
                g.cycles += 1;
                continue;
            }
        }
        let moving = (slot == 89) == (g.m[91] == 0);
        g.cycles += 5 + if moving { 4 } else { 1 } + if slot == 89 { 3 } else { 0 } + 25;
        g.m[DY] = y.wrapping_sub(feet).wrapping_add(1 + u8::from(moving));
        g.m[AGE] = 0;
        g.m[ACTION] = RIDE;
        return true;
    }
    false
}
fn jump(g: &mut Game) {
    g.m[DX] = g.m[DRIFT];
    g.m[137] = g.m[DY];
    let drop = g.m[AGE] / 4;
    g.m[DY] = 2u8.wrapping_sub(drop.min(6));
    g.m[AGE] = g.m[AGE].wrapping_add(1);
    g.cycles += 23 + if drop < 6 { 1 } else { 2 } + 21 + 3;
    if g.m[65] >= 220 {
        g.m[DY] = 255;
        g.m[AGE] = 12;
        g.cycles += 13;
    } else {
        g.cycles += 1;
        if grab_ladder(g) {
            g.cycles += 3;
            return;
        }
        land(g, true);
    }
    if board_lift(g) {
        return;
    }
    g.invoke(8385, check_platform);
    g.cycles += 8;
    if g.c {
        g.m[DX] = g.m[DX].wrapping_neg();
        g.m[DRIFT] = g.m[DX];
        g.cycles += 13;
    } else {
        g.cycles += 1;
    }
}
fn fall(g: &mut Game) {
    g.m[AGE] = g.m[AGE].wrapping_add(1);
    g.cycles += 12 + 3;
    if g.m[AGE] < 4 {
        g.m[DX] = g.m[DRIFT];
        g.m[DY] = 255;
        g.cycles += 14;
    } else {
        let speed = g.m[AGE] / 4;
        g.m[DX] = 0;
        g.m[DY] = !speed.min(3);
        g.cycles += 1 + 16 + if speed < 4 { 1 } else { 2 } + 5;
    }
    land(g, false);
}
fn ride(g: &mut Game) {
    if !over_lift(g, false) {
        g.m[AGE] = 0;
        g.m[DRIFT] = 0;
        g.m[ACTION] = FALL;
        g.cycles += 13;
    }
    g.m[DY] = 1;
    g.cycles += 17;
    face_travel(g);
    stop_at_wall(g, 8556);
    if g.m[65] >= 220 {
        g.m[79] = g.m[79].wrapping_add(1);
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
}

fn advance_player(g: &mut Game) {
    g.a = g.m[72];
    g.invoke(8575, draw_player);
    g.cycles += 9 + 21 + 4 + 26 + 4 + 12;
    for axis in 0..2 {
        let delta = g.m[DX + axis];
        g.m[64 + axis] = g.m[64 + axis].wrapping_add(delta);
        let offset = g.m[68 + axis].wrapping_add(delta);
        if offset >= 128 {
            g.m[66 + axis] = g.m[66 + axis].wrapping_sub(1);
            g.cycles += 5;
        } else {
            g.cycles += 1;
        }
        if offset.wrapping_sub(8) < 128 {
            g.m[66 + axis] = g.m[66 + axis].wrapping_add(1);
            g.cycles += 5;
        } else {
            g.cycles += 1;
        }
        g.m[68 + axis] = offset & 7;
    }
    let (pose, offset, charge) = match g.m[FACING] {
        0 => (12, g.m[69], 11),
        1..=127 => (6, g.m[68], 14),
        _ => (9, g.m[68], 15),
    };
    g.m[136] = pose;
    g.m[137] = 2;
    let climbing = g.m[ACTION] == CLIMB;
    let moving = g.m[if climbing { DY } else { DX }] != 0;
    g.cycles += charge
        + 10
        + if offset < 4 { 1 } else { 4 }
        + 7
        + u64::from(!climbing)
        + 5
        + if moving {
            1
        } else if climbing {
            5
        } else {
            2
        }
        + 14;
    let frame = if moving {
        [0, 1, 0, 2][usize::from(offset / 2)]
    } else {
        0
    };
    g.a = pose + frame;
    g.m[72] = g.a;
    g.invoke(8692, draw_player);
}

fn check_pickup(g: &mut Game) -> u16 {
    g.a = g.m[69];
    let y = g.m[67].wrapping_add(u8::from(g.a >= 4));
    g.m[137] = y;
    let cell = probe(g, 8708, g.m[66], y);
    g.m[136] = cell;
    g.cycles += 15 + 9 + 7;
    if cell & 12 == 0 {
        g.a = g.nz(0);
        g.cycles += 7;
        return g.resume();
    }
    let grain = cell & 8 != 0;
    if !grain {
        g.m[57] = g.m[57].wrapping_sub(1);
    }
    g.m[3244] = if grain { 5 } else { 6 };
    g.x = 168;
    g.y = 12;
    g.a = g.nz(7);
    g.cycles += if grain { 23 } else { 27 };
    g.call(if grain { 8789 } else { 8734 });
    0xfff1
}

fn collect(g: &mut Game, grain: bool) -> u16 {
    let slot = usize::from((g.m[136] >> 4).wrapping_add(g.m[78]));
    let index = if grain { 1312 } else { 1296 } + slot;
    g.m[index] = g.m[index].wrapping_sub(1);
    g.x = g.m[66];
    g.y = g.m[137];
    g.cycles += 37;
    if grain {
        g.invoke(8809, erase_grain);
        g.a = 5;
        g.x = 6;
        g.invoke(8816, add_score);
        g.a = g.nz(20);
        g.m[28] = 20;
        g.cycles += 21;
    } else {
        g.invoke(8754, erase_item);
        let points = g.m[LEVEL] / 4 + 1;
        g.a = points.min(10);
        g.x = 5;
        g.invoke(8772, add_score);
        g.cycles += 32 + if points < 10 { 1 } else { 2 };
    }
    g.resume()
}
