// The first two digits of a player's eight-byte decimal score are hidden.
fn add_score(g: &mut Game) {
    loop {
        let place = g.x;
        let slot = 40 + usize::from(place);
        g.m[127] = 8;
        g.y = g.m[slot];
        let sum = g.y.wrapping_add(g.a);
        if place == 3 {
            g.m[62] = g.m[62].wrapping_add(1);
            g.cycles += 24;
        } else {
            g.cycles += 20;
        }
        g.c = sum >= 10;
        g.a = if g.c { sum - 10 } else { sum };
        g.m[slot] = g.a;
        if !g.c {
            g.cycles += 9;
            score_digit(g);
            return;
        }
        g.cycles += 18;
        g.invoke(6863, score_digit);
        g.a = 1;
        g.x = g.nz(place.wrapping_sub(1));
        if g.x >= 128 {
            g.cycles += 12;
            return;
        }
        g.cycles += 7;
    }
}
fn score_digit(g: &mut Game) {
    let place = g.x;
    g.c = place >= 2;
    if !g.c {
        g.nz(place.wrapping_sub(2));
        g.cycles += 10;
        return;
    }
    let x = g.m[63].wrapping_add(5 * (place + 1));
    g.m[139..143].copy_from_slice(&[x, g.a, place, g.y]);
    for (digit, call) in [(g.y, 6900), (g.a, 6909)] {
        g.x = x;
        g.y = 247;
        g.a = digit;
        g.invoke(call, draw_digit);
    }
    g.cycles += 5 + 14 + 7 * u64::from(place + 1) - 1 + 16 + 14 + 9;
    g.x = g.nz(place);
}
fn draw_digit(g: &mut Game) {
    g.push(g.a);
    g.invoke(6916, screen_address);
    g.a = g.pop().wrapping_add(31);
    g.invoke(6923, sprite_descriptor);
    g.invoke(6926, xor_sprite);
    g.cycles += 35;
}

// High scores consist of eight unpacked decimal digits and an eight-byte name.
const SCORES: usize = 0x430;
fn seed_scores(g: &mut Game) {
    for entry in g.m[SCORES..SCORES + 160].as_chunks_mut::<16>().0 {
        entry[..8].fill(0);
        entry[4] = 1;
        entry[8..].copy_from_slice(b"A&F     ");
    }
    g.x = 1;
    g.invoke(10142, score_address);
    g.cycles += 5 + 10 * (9 + 48 + 4 + 5 * 13 - 1 + 32 + 8 * 11 - 1 + 18) - 1 + 6 - 48;
    g.m[138] = g.nz(0);
    g.a = 1;
    g.y = 4;
    g.c = true;
}
fn find_score(g: &mut Game) {
    g.cycles += 5;
    for rank in 1..=10 {
        g.m[138] = rank;
        g.x = rank;
        g.invoke(10195, score_address);
        g.cycles += 11;
        for digit in 0..8 {
            let old = g.m[g.ptr(118) + digit];
            let new = g.m[40 + digit];
            g.cycles += 11;
            if old < new {
                g.invoke(10223, insert_score);
                let row = g.ptr(118);
                g.m.copy_within(40..48, row);
                g.m[row + 8..row + 16].fill(32);
                g.cycles += 1 + 6 + 2 + 8 * 15 - 1 + 4 + 8 * 14 - 2 + 6;
                g.y = 7;
                g.a = 32;
                g.c = true;
                g.nz(0);
                return;
            }
            if old != new {
                g.y = digit as u8;
                g.cycles += 3;
                break;
            }
            g.y = digit as u8 + 1;
            g.cycles += if digit == 7 { 8 } else { 9 };
        }
        g.cycles += 13;
    }
    g.cycles += 5;
    g.m[138] = 11;
    g.a = 11;
    g.c = true;
    g.nz(0);
}
fn insert_score(g: &mut Game) {
    let rank = g.m[138];
    let slot = SCORES + 16 * usize::from(rank - 1);
    if rank < 10 {
        // The BBC routine leaves the last displaced row in scratch RAM.
        g.m.copy_within(slot..slot + 16, 48);
        g.m.copy_within(slot..SCORES + 144, slot + 16);
    }
    g.m[139] = rank - 1;
    g.x = rank;
    g.invoke(10294, score_address);
    g.cycles += 5 + u64::from(10 - rank) * (14 + 48 + 2 + 239 + 11 + 48 + 2 + 239 + 8) + 9 + 9 + 6;
}
fn show_scores(g: &mut Game) {
    g.m[138] = 1;
    text_at(g, 10306, 0x293f);
    g.m[10588..10590].copy_from_slice(&704u16.to_le_bytes());
    g.cycles += 27;
    for rank in 1..=10 {
        text_at(g, 10323, 0x2957);
        let tens = rank == 10;
        g.a = if tens { 49 } else { 32 };
        g.invoke(10342, Game::display_byte);
        g.a = 48 + rank % 10;
        g.invoke(10350, Game::display_byte);
        g.x = rank;
        g.invoke(10355, score_address);
        let row = g.ptr(118);
        g.cycles += 10 + 12 + if tens { 7 } else { 1 } + 6 + 13 + 9 + 5;
        g.m[139] = 0;
        for i in 0..8 {
            let digit = g.m[row + i];
            if digit == 0 {
                g.x = g.m[139];
            }
            if digit == 0 && g.m[139] == 0 {
                g.a = 32;
                g.cycles += 17;
            } else {
                g.a = 48 + digit;
                g.m[139] += 1;
                g.cycles += if digit == 0 { 22 } else { 17 };
            }
            g.invoke(10380, Game::display_byte);
            g.cycles += 13;
        }
        g.cycles += 7;
        g.a = 32;
        g.invoke(10390, Game::display_byte);
        for i in 8..16 {
            g.a = g.m[row + i];
            g.invoke(10395, Game::display_byte);
        }
        g.cycles += 8 * 18 - 1 + 12;
        g.m[138] += 1;
        if rank != 10 {
            let next = (g.ptr(10588) as u16) - 48;
            g.m[10588..10590].copy_from_slice(&next.to_le_bytes());
            g.cycles += 25;
        }
    }
    g.cycles += 7;
    g.a = 11;
    g.y = 16;
    g.c = true;
    g.nz(0);
}
