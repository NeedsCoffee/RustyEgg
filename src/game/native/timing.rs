//! Variable BBC cycle costs that affect frame pacing and sound offsets.
//! Keep timing independent of the order in which Rust evaluates the game rules.
use super::{Action, Direction, Facing, HenPhase};

pub(super) const fn platform_direction(left: bool) -> u64 {
    if left { 6 } else { 8 }
}

pub(super) const fn platform_height(height: u8) -> u64 {
    match height {
        0..super::Board::TILE_SIZE => 21,
        super::Board::TILE_SIZE..super::Board::AFTER_WRAP => 25,
        _ => 27,
    }
}

pub(super) fn player_input(action: Action, directions: u32) -> u64 {
    let dispatch = match action {
        Action::Walk => 1,
        Action::Climb => 10,
        Action::Jump => 7,
        Action::Fall => 15,
        Action::Ride => 16,
    };
    41 + 4 * u64::from(directions) + dispatch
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

pub(super) fn lift_step(second: bool, reset: bool) -> u64 {
    107 + 4 * u64::from(second) + 4 * u64::from(reset)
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

pub(super) fn tile_read(index: usize) -> u64 {
    26 + u64::from(index >= PAGE_SIZE)
}

pub(super) fn tile_write(index: usize) -> u64 {
    19 + u64::from(index >= PAGE_SIZE)
}

// The direction scan examined every bit through the highest set bit.
pub(super) fn direction_scan(mask: u8) -> u64 {
    let bits = mask.bit_width().max(1);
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

pub(super) const fn score_comparison(equal_digits: usize, qualifies: bool) -> u64 {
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

pub(super) const fn direction_probe(direction: Direction, accessible: bool) -> u64 {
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

pub(super) const PLAYER_SELECTION_POLLS: u16 = 25_600;

pub(super) const fn player_poll(remaining: u16) -> u64 {
    if remaining.is_multiple_of(256) { 14 } else { 7 }
}

// Each group takes 255 short steps and one longer step. Stop at the first
// completed step on or past the frame budget, including the final return.
pub(super) const DELAY_STEPS: u64 = 65_536;
const GROUP: u64 = 256;
const STEP_COST: u64 = 5;
const GROUP_COST: u64 = GROUP * STEP_COST + 4;

fn delay_cost(steps: u64) -> u64 {
    steps * STEP_COST + 4 * (steps / GROUP) + 5 * u64::from(steps == DELAY_STEPS)
}

pub(super) fn menu_delay(start: u64, budget: u64) -> (u64, u64) {
    let spent = delay_cost(start);
    let target = spent + budget.max(1);
    let groups = (target - 1) / GROUP_COST;
    let partial = (target - groups * GROUP_COST)
        .div_ceil(STEP_COST)
        .min(GROUP);
    let end = (groups * GROUP + partial).min(DELAY_STEPS);
    (end, delay_cost(end) - spent)
}

pub(super) const fn death_check(next: super::Phase, already_dead: bool) -> u64 {
    match (next, already_dead) {
        (super::Phase::Death, true) => 7,
        (super::Phase::Death, false) => 14,
        _ => 12,
    }
}

pub(super) fn level_check(next: super::Phase) -> u64 {
    match next {
        super::Phase::StartBonus => 6,
        super::Phase::Attract => 12,
        super::Phase::Input => 13,
        _ => unreachable!("invalid level result"),
    }
}

pub(super) enum TurnSlot {
    Inactive,
    Eliminated,
    Playing,
}
impl TurnSlot {
    pub(super) const fn cycles(self) -> u64 {
        match self {
            Self::Inactive => 18,
            Self::Eliminated => 26,
            Self::Playing => 34,
        }
    }
}

pub(super) const fn lift_contact(slot: usize, moving: bool) -> u64 {
    30 + if moving { 4 } else { 1 } + if slot == 0 { 3 } else { 0 }
}

pub(super) fn ladder_retry(high: bool) -> u64 {
    26 + u64::from(high)
}
pub(super) const fn walk_off_edge(right: bool) -> u64 {
    if right { 33 } else { 30 }
}
pub(super) const fn filter_reverse(direction: Direction) -> u64 {
    if direction.horizontal() { 33 } else { 31 }
}
