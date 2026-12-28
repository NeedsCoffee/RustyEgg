//! Timed access to the logical board. Reads outside the playfield are empty and writes require valid coordinates.

#[cfg(test)]
use super::trace_sites as sites;
use super::{Board, Game, Tile, timing};

/// Reject out-of-bounds probes before indexing the board.
fn read_tile(g: &mut Game, x: u8, y: u8) -> Tile {
    if y >= Board::HEIGHT || x >= Board::WIDTH {
        g.cycles += if y >= Board::HEIGHT { 13 } else { 17 };
        snapshot!(g, c = true, a = g.nz(0));
        return Tile::Empty;
    }
    let index = traced!(sites::READ_TILE_TO_TILE_INDEX, tile_index(g, x, y));
    g.cycles += timing::tile_read(index);
    let tile = g.state.board.at(index);
    snapshot!(g, a = g.nz(tile.byte()));
    tile
}

/// Write a known in-bounds cell and charge the address-dependent cost.
pub(super) fn store_tile(g: &mut Game, x: u8, y: u8, tile: Tile) {
    let index = traced!(sites::STORE_TILE_TO_TILE_INDEX, tile_index(g, x, y));
    g.cycles += timing::tile_write(index);
    g.state.board.store(index, tile);
}

/// Compute a row-major index while tracing the reference byte arithmetic.
pub(super) fn tile_index(g: &mut Game, x: u8, y: u8) -> usize {
    let row = Board::offset(0, y);
    let index = row + usize::from(x);
    let cost = timing::tile_index(row, index);
    g.cycles += cost;
    #[cfg(test)]
    {
        // The standalone interpreter test also probes invalid coordinates.
        let row = y.wrapping_mul(5).wrapping_add((y >> 6) & 1);
        let low = row << 2;
        let (index, overflow) = x.overflowing_add(low);
        g.state.work[3] = low;
        g.push(g.a);
        g.push(u8::from(row & 64 != 0) | (u8::from(low == 0) << 1) | (low & 128));
        g.sp = g.sp.wrapping_add(2);
        g.c = row & 64 != 0 || overflow;
        g.x = index;
        g.nz(g.a);
        if y >= Board::HEIGHT {
            g.cycles = g.cycles - cost + 50 + u64::from(overflow);
        }
    }
    index
}

/// Read terrain at a game probe site with its caller context.
pub(super) fn probe(g: &mut Game, x: u8, y: u8) -> Tile {
    #[cfg(test)]
    let call = g.trace_site;
    snapshot!(g, x = x, y = y);
    traced!(call, read_tile(g, x, y))
}
