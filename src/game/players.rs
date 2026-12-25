// Four 64-byte records hold scores, bonuses and collected objects.
// The active player also has a working copy in zero page.
const PLAYER: usize = 93;
const LEVEL: usize = 80;
const RECORD: usize = 78;
const PLAYERS: usize = 0x500;

fn init_player(g: &mut Game) {
    let offset = g.m[PLAYER] << 6;
    let record = PLAYERS + usize::from(offset);
    let bonus = g.m[LEVEL].wrapping_add(1);
    g.m[record + 8] = bonus.min(9);
    g.m[record + 9..record + 12].fill(0);
    g.m[record + 16..record + 48].fill(0);
    g.c = bonus >= 10;
    g.cycles += 330 + u64::from(g.c);
    g.x = offset + 16;
    g.y = 0;
    g.a = g.nz(0);
}

fn load_player(g: &mut Game) {
    let player = g.m[PLAYER];
    g.m[LEVEL] = g.m[36 + usize::from(player)];
    g.m[RECORD] = player << 6;
    let record = PLAYERS + usize::from(g.m[RECORD]);
    g.m.copy_within(record..record + 8, 40);
    g.m.copy_within(record + 8..record + 12, 58);
    g.cycles += 276 + 7 * u64::from(player);
    g.c = true;
    g.y = 4;
    g.x = 255;
    g.a = g.nz(13 + 34 * player);
    g.m[63] = g.a;
}

fn save_player(g: &mut Game) {
    let player = usize::from(g.m[PLAYER]);
    g.m[36 + player] = g.m[LEVEL];
    let record = PLAYERS + usize::from(g.m[RECORD]);
    g.m.copy_within(40..48, record);
    g.m.copy_within(58..62, record + 8);
    g.cycles += 240;
    g.a = g.m[61];
    g.x = g.m[RECORD] + 4;
    g.y = 4;
    g.nz(0);
    g.c = true;
}

fn reset_state(g: &mut Game) {
    let difficulty = g.m[LEVEL] / 8;
    g.m[92] = g.m[LEVEL] % 8;
    g.m[77] = difficulty;
    g.m[53] = u8::from(difficulty != 0);
    g.m[55] = if difficulty < 4 { 8 } else { 5 };
    for i in [56, 54, 62, 79, 28] {
        g.m[i] = 0;
    }
    g.m[102..106].fill(118);
    g.c = difficulty >= 4;
    g.x = difficulty;
    g.a = g.nz(118);
    g.cycles += 85 + 4 * u64::from(difficulty != 0) + u64::from(g.c);
}

// The original feedback calculation consumes the caller's carry.
fn random_byte(g: &mut Game) {
    let seed = u32::from_be_bytes(g.m[102..106].try_into().unwrap());
    let feedback = (g.m[102] & 72) + 56 + u8::from(g.c);
    g.a = feedback << 2;
    g.c = seed >> 31 != 0;
    let next = (seed << 1) | u32::from((feedback >> 6) & 1);
    g.m[102..106].copy_from_slice(&next.to_be_bytes());
    g.nz(g.m[102]);
    g.cycles += 37;
}

fn score_address(g: &mut Game) {
    g.x = g.x.wrapping_sub(1);
    let address = 0x430 + 16 * u16::from(g.x & 63);
    [g.m[118], g.m[119]] = address.to_le_bytes();
    g.a = g.nz(g.m[119]);
    g.c = false;
    g.cycles += 48;
}
