//! Variable BBC cycle costs that affect frame pacing and sound offsets.
//! Keep timing independent of the order in which Rust evaluates the game rules.
use super::{Action, Direction, Facing, HenPhase};

pub(super) fn player_input(action: Action, directions: u8) -> u64 {
    let dispatch = match action {
        Action::Walk => 1,
        Action::Climb => 10,
        Action::Jump => 7,
        Action::Fall => 15,
        Action::Ride => 16,
    };
    41 + 4 * u64::from(directions.count_ones()) + dispatch
}

pub(super) fn player_pose(facing: Facing, offset: u8, climbing: bool, moving: bool) -> u64 {
    let facing_cost = match facing {
        Facing::Front => 11,
        Facing::Right => 14,
        Facing::Left => 15,
    };
    let motion = match (climbing, moving) {
        (true, true) => 1,
        (true, false) => 5,
        (false, true) => 2,
        (false, false) => 3,
    };
    facing_cost + 37 + 3 * u64::from(offset >= 4) + motion
}

pub(super) fn duck_pursuit(right: bool, up: bool) -> u64 {
    55 + 2 * u64::from(right) + 2 * u64::from(up)
}

pub(super) fn lift_step(second: bool, y: u8) -> u64 {
    107 + 4 * u64::from(second) + 4 * u64::from(y == 224)
}

const PAGE_SIZE: usize = 256;

fn page_crossing(base: usize, address: usize) -> u64 {
    u64::from(base / PAGE_SIZE != address / PAGE_SIZE)
}

pub(super) fn sprite_pixel(row: usize, pixel: usize) -> u64 {
    13 + page_crossing(row, pixel)
}

pub(super) fn tile_index(row: usize, index: usize) -> u64 {
    50 + page_crossing(row, index)
}

pub(super) fn tile_access(index: usize, write: bool) -> u64 {
    let base = if write { 19 } else { 26 };
    base + u64::from(index >= PAGE_SIZE)
}

// The direction scan examined every bit through the highest set bit.
pub(super) fn direction_scan(mask: u8) -> u64 {
    let bits = (u8::BITS - mask.leading_zeros()).max(1);
    10 + u64::from(bits * 10 + mask.count_ones())
}

pub(super) fn hen_step(direction: Direction, changes_tile: bool) -> u64 {
    let travel = match direction {
        Direction::Left => 9,
        Direction::Right => 13,
        Direction::Up => 17,
        Direction::Down | Direction::Idle => 16,
    };
    58 + travel + 6 * u64::from(changes_tile)
}

pub(super) fn hen_peck(direction: Direction, phase: HenPhase) -> u64 {
    47 + u64::from(phase != HenPhase::Choose)
        + 3 * u64::from(direction == Direction::Left)
        + 3 * u64::from(phase == HenPhase::Peck)
}

pub(super) fn score_comparison(equal_digits: usize, qualifies: bool) -> u64 {
    // Equal digits cost 20 cycles except for the final digit of a tie.
    let finish = if qualifies {
        259
    } else if equal_digits == 8 {
        12
    } else {
        27
    };
    59 + 20 * equal_digits as u64 + finish
}

pub(super) fn score_digit(earns_life: bool, carry: bool) -> u64 {
    29 + 4 * u64::from(earns_life) + 9 * u64::from(carry)
}

pub(super) fn direction_probe(direction: Direction, accessible: bool) -> u64 {
    match (direction, accessible) {
        (Direction::Left, true) => 3,
        (_, true) => 8,
        (Direction::Right, false) => 2,
        (_, false) => 1,
    }
}

pub(super) fn countdown_digit(old: u8) -> u64 {
    106 + 6 * u64::from(old == 0)
}
