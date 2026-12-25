// BBC addresses are the labels at which the host can suspend gameplay.
// Keep the original return bytes for the menu's non-local exits and replays.
fn suspend(g: &mut Game, target: u16, next: u16, cycles: u64) -> u16 {
    g.cycles += cycles;
    g.call(next - 1);
    target
}
fn finish(g: &mut Game, cycles: u64) -> u16 {
    g.cycles += cycles;
    g.resume()
}
fn poll_key(g: &mut Game, key: u8, next: u16) -> u16 {
    g.x = key;
    g.y = 255;
    g.a = g.nz(129);
    suspend(g, 0xfff4, next, 12)
}
fn sound(g: &mut Game, address: u8, next: u16) -> u16 {
    g.x = address;
    g.y = 12;
    g.a = g.nz(7);
    suspend(g, 0xfff1, next, 12)
}
fn wait(g: &mut Game, units: u8, next: u16) -> u16 {
    g.a = g.nz(units);
    suspend(g, 0x2c5e, next, 8)
}

fn movement_sound(g: &mut Game) -> u16 {
    g.a = g.nz(g.m[DX] | g.m[DY]);
    if g.a == 0 {
        return finish(g, 14);
    }
    g.a = g.nz(g.m[56] & 1);
    if g.a != 0 {
        return finish(g, 22);
    }
    let age = g.m[AGE];
    g.cycles += 17;
    g.m[3228] = match g.m[ACTION] {
        WALK => {
            g.cycles += 10;
            100
        }
        CLIMB => {
            g.cycles += 15;
            g.c = true;
            150
        }
        JUMP if age < 11 => {
            g.cycles += 36;
            g.c = false;
            150 + age * 2
        }
        JUMP | FALL => {
            let jumping = g.m[ACTION] == JUMP;
            g.cycles += if jumping { 35 } else { 33 };
            let base: u8 = if jumping { 190 } else { 110 };
            let first = base.wrapping_sub(age);
            let second = u16::from(age) + u16::from(age > base);
            g.c = u16::from(first) >= second;
            first.wrapping_sub(second as u8)
        }
        _ => {
            g.c = true;
            g.a = g.nz(g.m[DX]);
            if g.a == 0 {
                return finish(g, 32);
            }
            g.cycles += 29;
            100
        }
    };
    g.cycles += 4;
    sound(g, 152, 0xc97)
}

fn spawn(g: &mut Game) -> u16 {
    if g.m[85] != 0 {
        g.m[89..92].copy_from_slice(&[8, 90, 0]);
        g.m[127] = 2;
        for (height, call) in [(8, 11956), (90, 11971)] {
            g.a = 5;
            g.invoke(call, sprite_descriptor);
            g.x = g.m[88];
            g.y = height;
            g.invoke(call + 7, screen_address);
            g.invoke(call + 10, xor_sprite);
        }
        g.cycles += 77;
    } else {
        g.cycles += 6;
    }
    g.m[48..53].copy_from_slice(&[4, 204, 0, 0, 0]);
    g.a = 0;
    g.invoke(12000, draw_bird);
    let difficulty = g.m[77];
    if difficulty == 1 {
        g.m[87] = 0;
    }
    if difficulty >= 3 {
        g.m[87] = 5;
    }
    g.cycles +=
        27 + 12 + if difficulty == 1 { 5 } else { 1 } + 4 + if difficulty >= 3 { 5 } else { 1 };
    for i in 0..g.m[87] {
        g.m[136] = i;
        let index = usize::from(i);
        g.m[1024 + index] = g.m[1034 + index] << 3;
        g.m[1029 + index] = (g.m[1039 + index] << 3).wrapping_add(20);
        g.m[1044 + index] = 0;
        g.m[1049 + index] = 0;
        g.m[1054 + index] = 2;
        g.invoke(12067, draw_hen);
        g.cycles += 75;
    }
    g.x = g.m[87];
    g.m[136] = g.x;
    g.c = true;
    g.cycles += 15;
    wait(g, 3, 0x2f2c)
}

fn run_controls(g: &mut Game, phase: u16) -> u16 {
    match phase {
        0x900 | 0x903 => {
            let show = phase == 0x900;
            text_at(
                g,
                if show { 2974 } else { 2313 },
                if show { 0xbf8 } else { 0xab2 },
            );
            g.a = 172;
            g.x = 0;
            g.y = g.nz(255);
            suspend(
                g,
                0xfff4,
                if show { 0xba8 } else { 0x913 },
                if show { 25 } else { 22 },
            )
        }
        0xba8 => {
            show_bindings(g);
            g.resume()
        }
        0x913 => {
            g.m[118] = g.x;
            g.m[119] = g.y;
            g.m[96] = 0;
            g.m[40] = 84;
            text_at(g, 2341, KEY_PROMPTS[0].1);
            g.cycles += 26;
            0x926
        }
        0x926 | 0x932 | 0x93e | 0x94a | 0x956 => suspend(g, 0x95c, phase + 3, 6),
        0x929 | 0x935 | 0x941 | 0x94d => {
            let i = usize::from((phase - 0x929) / 12);
            g.m[KEY_PROMPTS[i].0] = g.a;
            text_at(g, phase + 8, KEY_PROMPTS[i + 1].1);
            g.cycles += 13;
            phase + 9
        }
        0x959 => {
            g.m[101] = g.a;
            finish(g, 9)
        }
        0x95c | 0x96b => {
            g.a = 121;
            g.x = g.nz(if phase == 0x95c { 128 } else { 129 });
            suspend(g, 0xfff4, phase + 7, 10)
        }
        0x963 | 0x972 => {
            g.a = g.nz(g.x);
            if g.a < 128 {
                g.cycles += 5;
                return phase + 8;
            }
            g.x = g.nz(u8::from(phase == 0x972));
            g.cycles += 9;
            0x983
        }
        0x97a => {
            g.a = g.nz(122);
            suspend(g, 0xfff4, 0x97f, 8)
        }
        0x97f => {
            g.c = g.x == 255;
            g.cycles += 4 + u64::from(g.c);
            if g.c { 0x95c } else { 0x983 }
        }
        0x983 => {
            g.m[136] = g.x;
            g.m[137] = !g.x;
            g.y = g.m[96];
            g.m[139..143].copy_from_slice(&[g.x & 15, g.x & 240, 0, 0]);
            g.cycles += 35;
            0x99c
        }
        0x99c => {
            let key = g.m[40 + usize::from(g.y)];
            g.cycles += 8;
            g.c = g.x >= key;
            if g.x == key {
                g.cycles += 1;
                return 0x95c;
            }
            for (i, mask) in [(139, 15), (140, 240)] {
                g.c = (key & mask) >= g.m[i];
                g.cycles += 11;
                if key & mask == g.m[i] {
                    g.m[i + 2] += 1;
                    g.cycles += 5;
                } else {
                    g.cycles += 1;
                }
            }
            0x9b8
        }
        0x9b8 => {
            g.y = g.y.wrapping_sub(1);
            g.cycles += 4;
            if g.y < 128 {
                g.cycles += 1;
                return 0x99c;
            }
            for slot in [141, 142] {
                g.cycles += 5;
                if g.m[slot] == 0 {
                    g.cycles += 1;
                    return 0x9d4;
                }
            }
            g.a = 214;
            g.x = 1;
            g.y = g.nz(0);
            suspend(g, 0xfff4, 0x9cc, 12)
        }
        0x9cc => {
            g.a = 7;
            g.invoke(2512, Game::display_byte);
            g.cycles += 11;
            0x95c
        }
        0x9d4 => {
            g.m[96] += 1;
            g.y = g.m[96];
            g.a = g.x;
            g.m[40 + usize::from(g.y)] = g.x;
            g.cycles += 15;
            key_label(g);
            g.resume()
        }
        0x1a3b | 0x1a48 => poll_key(g, 171, phase + 9),
        0x1a44 | 0x1a51 | 0x1a5e => {
            g.c = true;
            if g.y == 0 {
                g.cycles += 5;
                return if phase == 0x1a44 { 0x1a6e } else { 0x1a67 };
            }
            g.cycles += 4;
            match phase {
                0x1a44 => 0x1a48,
                0x1a51 => poll_key(g, 143, 0x1a5e),
                _ => {
                    g.a = g.nz(128);
                    g.m[96] = 128;
                    finish(g, 11)
                }
            }
        }
        0x1a67 => suspend(g, 0x1a6e, 0x1a6a, 6),
        0x1a6a => {
            g.cycles += 5;
            if g.m[96] == 0 {
                g.cycles += 1;
                0x1a48
            } else {
                0x1a6e
            }
        }
        0x1a6e | 0x1a7b | 0x1a80 | 0x1a85 | 0x1a8a => {
            let next = if phase == 0x1a6e {
                g.m[96] = 0;
                g.m[128] = 1;
                g.cycles += 10;
                0x1a7b
            } else {
                phase + 5
            };
            g.x = g.nz(g.m[97 + usize::from((next - 0x1a7b) / 5)]);
            suspend(g, 0x1a90, next, 9)
        }
        0x1a90 => {
            g.y = 255;
            g.a = g.nz(129);
            suspend(g, 0xfff4, 0x1a97, 10)
        }
        0x1a97 => {
            if g.y != 0 {
                g.a = g.m[96] | g.m[128];
                g.m[96] = g.a;
                g.cycles += 13;
            } else {
                g.cycles += 5;
            }
            g.c = g.m[128] >= 128;
            g.m[128] = g.nz(g.m[128] << 1);
            finish(g, 11)
        }
        0x1a8f => finish(g, 6),
        _ => unreachable!(),
    }
}
