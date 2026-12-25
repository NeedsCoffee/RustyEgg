// Keyboard labels are length-prefixed strings, except printable characters
// (quoted) and function keys (f0 through f9).
fn key_label(g: &mut Game) {
    if g.x < 2 {
        let shift = g.x == 0;
        g.cycles += if shift { 21 } else { 22 };
        text_at(g, 2734, if shift { 0xb8a } else { 0xb90 });
    } else {
        g.y = g.m[136];
        let address = g.ptr(118) + usize::from(g.y);
        let key = g.m[address];
        g.cycles += 17 + u64::from((address & 255) < usize::from(g.y));
        if (33..127).contains(&key) {
            g.push(key);
            g.a = 39;
            g.invoke(2563, Game::display_byte);
            g.a = g.pop();
            g.invoke(2567, Game::display_byte);
            g.a = 39;
            g.invoke(2572, Game::display_byte);
            g.c = false;
            g.cycles += 36;
        } else {
            g.cycles += if key < 33 { 2 } else { 6 };
            let labels = [
                (0, 38),
                (1, 42),
                (2, 52),
                (27, 63),
                (32, 70),
                (127, 76),
                (13, 83),
                (139, 90),
                (140, 95),
                (141, 106),
                (142, 118),
                (143, 129),
            ];
            if let Some(i) = labels.iter().position(|&(code, _)| code == key) {
                g.cycles += 5 * i as u64 + 17;
                text_at(g, 2734, 0xb00 + labels[i].1);
            } else {
                g.cycles += 60;
                g.c = key >= 128;
                if (128..138).contains(&key) {
                    g.push(key);
                    g.a = b'f';
                    g.invoke(2721, Game::display_byte);
                    g.a = g.pop() - 80;
                    g.invoke(2728, Game::display_byte);
                    g.cycles += 36;
                } else {
                    g.cycles += if key < 128 { 5 } else { 9 };
                }
            }
        }
    }
    g.a = g.nz(g.m[137]);
    g.cycles += 9;
}

fn bound_key(g: &mut Game) {
    g.x = !g.a;
    g.m[136] = g.x;
    g.cycles += 10;
    key_label(g);
}
const KEY_PROMPTS: [(usize, u16); 5] = [
    (100, 0xadc),
    (99, 0xae9),
    (98, 0xaf8),
    (97, 0xb07),
    (101, 0xb17),
];

fn show_bindings(g: &mut Game) {
    g.m[118] = g.x;
    g.m[119] = g.y;
    for (i, (slot, label)) in KEY_PROMPTS.into_iter().enumerate() {
        let call = 2994 + 12 * i as u16;
        text_at(g, call, label);
        g.a = g.m[slot];
        g.invoke(call + 5, bound_key);
    }
    text_at(g, 3054, 0xc09);
    g.cycles += 6 + 5 * 19 + 10 + 6;
}
// &196c
fn next_row(g: &mut Game) {
    g.m[114] = g.m[114].wrapping_add(1);
    g.a = g.m[114] & 7;
    if g.a != 0 {
        g.m[112] = g.nz(g.m[112].wrapping_add(1));
        g.cycles += 23;
        return;
    }
    // Move from the last scanline in one band to the next band.
    g.m[114] = 0;
    let (address, overflow) = (g.ptr(112) as u16).overflowing_add(640 - 7);
    [g.m[112], g.m[113]] = address.to_le_bytes();
    g.c = overflow;
    g.a = g.nz(g.m[113]);
    g.cycles += 40;
}
// &1a0c

fn draw_tile(g: &mut Game) {
    g.push(g.a);
    g.x = (g.x << 3) | ((g.x >> 6) & 3);
    g.y = (g.y << 3) | 7;
    g.invoke(6685, screen_address);
    g.a = g.pop();
    g.invoke(6689, sprite_descriptor);
    g.invoke(6692, xor_sprite);
    g.cycles += 59;
}

fn text_at(g: &mut Game, call: u16, addr: u16) {
    [g.x, g.y] = addr.to_le_bytes();
    g.invoke(call, print_string);
}

fn print_string(g: &mut Game) {
    let addr = usize::from(u16::from_le_bytes([g.x, g.y]));
    g.m[112] = g.x;
    g.m[113] = g.y;
    let len = g.m[addr];
    g.m[117] = len;
    let count = if len == 0 { 256 } else { usize::from(len) };
    for i in 1..=count {
        g.a = g.m[addr + (i & 255)];
        g.invoke(6709, Game::display_byte);
    }
    g.cycles += 21 + 19 * count as u64 + ((addr & 255) + count.min(255)).saturating_sub(255) as u64;
    g.y = len;
    g.nz(0);
    g.c = true;
}
