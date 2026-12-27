use super::Game;

// Each player keeps a score, bonus and list of collected objects between turns.

pub(super) fn init_player(g: &mut Game) {
    let bonus = g.state.level.wrapping_add(1);
    let record = g.state.active_record_mut();
    record.bonus[0] = bonus.min(9);
    record.bonus[1..].fill(0);
    record.bonus_done = Default::default();
    record.reset_pickups();
    snapshot!(g, c = bonus >= 10);
    g.cycles += 330 + u64::from(bonus >= 10);
    snapshot!(g, x = (g.state.player << 6) + 16, y = 0, a = g.nz(0));
}

pub(super) fn load_player(g: &mut Game) {
    let player = g.state.player;
    g.state.load_turn();
    #[cfg(test)]
    {
        g.state.record = player << 6;
    }
    g.cycles += 276 + 7 * u64::from(player);
    snapshot!(g, c = true, y = 4, x = 255, a = g.nz(13 + 34 * player));
    g.state.score_x = 13 + 34 * player;
}

pub(super) fn save_player(g: &mut Game) {
    g.state.save_turn();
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
    g.state.schedule = Default::default();
    g.state.hen_index = 0;
    g.state.extra_life = Default::default();
    g.state.dead = 0;
    g.state.freeze = 0;
    g.state.rng.reset();
    snapshot!(g, c = difficulty >= 4, x = difficulty, a = g.nz(118));
    g.cycles += 85 + 4 * u64::from(difficulty != 0) + u64::from(difficulty >= 4);
}

// The incoming carry affects the test snapshot, but cannot reach bit six.
pub(super) fn random_byte(g: &mut Game) -> u8 {
    #[cfg(test)]
    {
        let seed = g.state.rng.seed();
        let feedback = (g.state.rng.byte() & 72) + 56;
        snapshot!(g, a = (feedback + u8::from(g.c)) << 2, c = seed >> 31 != 0);
    }
    let byte = g.state.rng.advance();
    #[cfg(test)]
    g.nz(byte);
    g.cycles += 37;
    byte
}

#[cfg(test)]
pub(super) fn trace_score_row(g: &mut Game, rank: u8) {
    g.x = rank - 1;
    g.state.source = (0x430 + 16 * u16::from(rank - 1)).to_le_bytes();
    g.a = g.nz(g.state.source[1]);
    g.c = false;
}
