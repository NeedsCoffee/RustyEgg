// &1902. Each bit of sprite data selects one of the two interleaved
// pixels in a Mode 2 byte. The same operation erases the old image.
fn xor_sprite(g: &mut Game) {
    loop {
        let base = g.ptr(112);
        let mut source = g.ptr(118);
        let mut remaining = g.m[122];
        let mut half = g.m[115];
        let mut mask = g.m[127] >> half;
        let mut column = 0u8;
        let mut cycles = if half == 0 { 54 } else { 59 };
        'row: loop {
            let data = g.m[source];
            for bit in (0..8).rev() {
                let set = data & (1 << bit) != 0;
                let dst = base + usize::from(column);
                if set {
                    g.a = g.m[dst] ^ mask;
                    g.m[dst] = g.a;
                    cycles += 21 + u64::from((base ^ dst) >= 256);
                } else {
                    cycles += 8;
                }
                if bit == 0 {
                    source += 1;
                    cycles += if source & 255 == 0 { 26 } else { 22 };
                    remaining = remaining.wrapping_sub(1);
                    if remaining == 0 {
                        cycles += 1;
                        g.c = set;
                        break 'row;
                    }
                    cycles += 14;
                    g.a = 8;
                } else {
                    cycles += 8;
                }
                half ^= 1;
                if half == 0 {
                    column = column.wrapping_add(8);
                    mask = g.m[127];
                    g.a = 2;
                    cycles += 34;
                } else {
                    mask >>= 1;
                    cycles += 13;
                }
            }
        }
        g.cycles += cycles + 7;
        [g.m[118], g.m[119]] = (source as u16).to_le_bytes();
        g.m[120] = g.m[120].wrapping_sub(1);
        if g.m[120] == 0 {
            g.m[129] = 2 - half;
            g.m[130] = mask;
            g.m[131] = 0;
            g.m[132] = 0;
            g.m[135] = 0;
            g.x = g.nz(0);
            g.y = column;
            g.cycles += 7;
            return;
        }
        g.cycles += 9;
        g.call(6503);
        next_row(g);
        g.sp = g.sp.wrapping_add(2);
    }
}
