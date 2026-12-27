use super::Game;

// Each player keeps a score, bonus and list of collected objects between turns.

pub(super) fn init_player(g: &mut Game) {
    let record = &mut g.state.records[usize::from(g.state.player)];
    let bonus = g.state.level.wrapping_add(1);
    record.bonus[0] = bonus.min(9);
    record.bonus[1..].fill(0);
    record.bonus_done = Default::default();
    record.pickups.fill(0);
    snapshot!(g, c = bonus >= 10);
    g.cycles += 330 + u64::from(bonus >= 10);
    snapshot!(g, x = (g.state.player << 6) + 16, y = 0, a = g.nz(0));
}

pub(super) fn load_player(g: &mut Game) {
    let player = g.state.player;
    g.state.level = g.state.levels[usize::from(player)];
    #[cfg(test)]
    {
        g.state.record = player << 6;
    }
    let record = &g.state.records[usize::from(player)];
    g.state.score = record.score;
    g.state.bonus = record.bonus;
    g.state.bonus_done = record.bonus_done;
    g.cycles += 276 + 7 * u64::from(player);
    snapshot!(g, c = true, y = 4, x = 255, a = g.nz(13 + 34 * player));
    g.state.score_x = 13 + 34 * player;
}

pub(super) fn save_player(g: &mut Game) {
    let player = usize::from(g.state.player);
    g.state.levels[player] = g.state.level;
    let record = &mut g.state.records[player];
    record.score = g.state.score;
    record.bonus = g.state.bonus;
    record.bonus_done = g.state.bonus_done;
    g.cycles += 240;
    #[cfg(test)]
    {
        g.a = g.state.bonus_done;
        g.x = g.state.record + 4;
        g.y = 4;
        g.nz(0);
        g.c = true;
    }
}

pub(super) fn reset_state(g: &mut Game) {
    let difficulty = g.state.level / 8;
    g.state.layout = g.state.level % 8;
    g.state.difficulty = difficulty;
    #[cfg(test)]
    {
        g.state.duck_free = u8::from(difficulty != 0);
    }
    #[cfg(not(test))]
    {
        g.state.duck_free = difficulty != 0;
    }
    g.state.last_hen = if difficulty < 4 { 8 } else { 5 };
    g.state.update_slot = 0;
    g.state.hen_index = 0;
    g.state.extra_life = 0;
    g.state.dead = 0;
    g.state.freeze = 0;
    g.state.seed.fill(118);
    snapshot!(g, c = difficulty >= 4, x = difficulty, a = g.nz(118));
    g.cycles += 85 + 4 * u64::from(difficulty != 0) + u64::from(difficulty >= 4);
}

// The incoming carry affects the test snapshot, but cannot reach bit six.
pub(super) fn random_byte(g: &mut Game) {
    let seed = u32::from_be_bytes(g.state.seed);
    let feedback = (g.state.seed[0] & 72) + 56;
    snapshot!(g, a = (feedback + u8::from(g.c)) << 2, c = seed >> 31 != 0);
    let next = (seed << 1) | u32::from((feedback >> 6) & 1);
    g.state.seed = next.to_be_bytes();
    #[cfg(test)]
    g.nz(g.state.seed[0]);
    g.cycles += 37;
}

#[cfg(test)]
pub(super) fn trace_score_row(g: &mut Game, rank: u8) {
    g.x = rank - 1;
    g.state.source = (0x430 + 16 * u16::from(rank - 1)).to_le_bytes();
    g.a = g.nz(g.state.source[1]);
    g.c = false;
}
