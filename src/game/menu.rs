// Boot, player selection and attract-mode screens. OS key scans may
// yield to the host, so resume at the exact poll following each wait.
fn menu(g: &mut Game, phase: u16) -> u16 {
    match phase {
        0x2ad7 => {
            g.a = 140;
            g.x = 12;
            g.y = g.nz(0);
            suspend(g, 0xfff4, 0x2ae0, 12)
        }
        0x2b15 => {
            for (byte, call) in [(22, 11033), (2, 11038), (5, 11043), (5, 11048)] {
                g.a = byte;
                g.invoke(call, Game::display_byte);
            }
            g.m[97..102].copy_from_slice(&[152, 153, 158, 190, 157]);
            g.invoke(11071, seed_scores);
            g.cycles += 63;
            0x2b40
        }
        0x2b40 | 0x2b49 | 0x2b52 => {
            g.x = 209 + 14 * ((phase - 0x2b40) / 9) as u8;
            g.y = 47;
            g.a = g.nz(8);
            suspend(g, 0xfff1, phase + 9, 12)
        }
        0x2b5b => {
            for i in (0..16).rev() {
                g.m[11128] = i as u8;
                g.m[11129] = g.m[11133 + i];
                text_at(g, 11120, 0x2b76);
            }
            g.m[136] = g.nz(255);
            finish(g, 5 + 16 * 33 - 1 + 6)
        }
        0x2b8d => {
            text_at(g, 11155, 0x2c44);
            g.cycles += 10;
            0x2b94
        }
        0x2b94 => {
            g.m[139] = 0;
            g.m[140] = 100;
            g.cycles += 10;
            0x2b9c
        }
        0x2b9c => poll_key(g, 207, 0x2ba5),
        0x2ba5 | 0x2bb7 | 0x2bc9 | 0x2bdb => {
            g.c = true;
            let number = 1 + ((phase - 0x2ba5) / 18) as u8;
            if g.y != 0 {
                g.m[94] = number;
                g.m[95] = number;
                g.c = false;
                g.a = g.nz(48 + number);
                g.invoke(11258, Game::display_byte);
                g.cycles += 25;
                return wait(g, 5, 0x2c00);
            }
            g.cycles += 5;
            if number < 4 {
                return poll_key(g, [206, 238, 237][usize::from(number - 1)], phase + 18);
            }
            for i in [139, 140] {
                g.m[i] = g.m[i].wrapping_sub(1);
                g.cycles += 7;
                if g.m[i] != 0 {
                    g.cycles += 1;
                    return 0x2b9c;
                }
            }
            g.pop();
            let high = g.pop();
            g.a = g.nz(high);
            g.cycles += 11;
            0x29ae
        }
        0x2c00 => {
            initialise_players(g);
            g.resume()
        }
        0x2c6f => {
            g.m[27] = g.sp;
            g.invoke(11380, title_screen);
            g.cycles += 11;
            0x2c75
        }
        0x2c75 => {
            g.a = 16;
            g.invoke(11385, Game::display_byte);
            g.invoke(11388, draw_title);
            g.invoke(11391, show_scores);
            g.cycles += 20;
            0x2c80
        }
        0x2c80 | 0x2ca7 => {
            g.invoke(phase + 2, instructions);
            g.a = g.nz(30);
            g.m[138] = 30;
            suspend(g, 0x2db0, phase + 10, 17)
        }
        0x2c91 | 0x2cb8 => {
            g.a = g.nz(20);
            g.m[138] = 20;
            suspend(g, 0x2db0, phase + 7, 11)
        }
        0x2c8a | 0x2c98 | 0x2cb1 | 0x2cbf => {
            g.m[138] = g.nz(g.m[138].wrapping_sub(1));
            if g.m[138] != 0 {
                return suspend(g, 0x2db0, phase, 14);
            }
            match phase {
                0x2c98 => {
                    g.a = 16;
                    g.invoke(11424, Game::display_byte);
                    g.invoke(11427, draw_title);
                    suspend(g, 0x900, 0x2ca7, 27)
                }
                0x2cbf => {
                    g.cycles += 10;
                    0x2c75
                }
                _ => suspend(g, 0x2cc6, phase + 7, 13),
            }
        }
        0x2cc6 => {
            g.invoke(11464, random_byte);
            g.m[LEVEL] = g.m[102] & 7;
            g.m[92] = g.m[LEVEL];
            g.invoke(11475, draw_level);
            suspend(g, 0x2e9c, 0x2cd7, 29)
        }
        0x2d88 => poll_key(g, 174, 0x2d91),
        0x2d91 => {
            g.c = true;
            if g.y == 0 {
                g.cycles += 5;
                return poll_key(g, 185, 0x2da2);
            }
            g.x = g.nz(g.m[27]);
            g.sp = g.x;
            finish(g, 15)
        }
        0x2da2 => {
            g.c = true;
            if g.y == 0 {
                g.nz(0);
                return finish(g, 10);
            }
            g.x = g.nz(g.m[27]);
            g.sp = g.x;
            suspend(g, 0x903, 0x2dad, 16)
        }
        0x2dad => {
            g.cycles += 3;
            0x2c75
        }
        0x2db0 => suspend(g, 0x2d88, 0x2db3, 6),
        0x2db3 => {
            g.x = 0;
            g.y = g.nz(0);
            g.cycles += 4;
            0x2db7
        }
        0x2db7 => {
            g.x = g.nz(g.x.wrapping_sub(1));
            if g.x != 0 {
                g.cycles += 5;
                return phase;
            }
            g.y = g.nz(g.y.wrapping_sub(1));
            if g.y != 0 {
                g.cycles += 9;
                phase
            } else {
                finish(g, 14)
            }
        }
        _ => unreachable!(),
    }
}
