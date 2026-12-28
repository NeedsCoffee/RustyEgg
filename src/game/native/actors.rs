//! Actor drawing uses XOR. The schedule chooses one bird or timer update before all contact checks.

use super::super::assets::SpriteId;
use super::Direction;
use super::Game;
use super::Hen;
use super::countdown::advance_clock;
use super::drawing::{draw_tile, xor_sprite};
use super::pixel_position;
use super::random_byte;
use super::select_sprite;
use super::terrain::{probe, store_tile};
use super::timing;
#[cfg(test)]
use super::trace_sites as sites;
use super::{HenPhase, Update};
use super::{Pickup, Tile};
use crate::game::state::SpriteColour;

// A descending player can contact the platform one row above
// the foot probe. The two sides have different edge and subpixel limits.
/// Test the leading edge against bounds and terrain for the current displacement.
pub(super) fn check_platform(g: &mut Game) -> bool {
    let dx = g.state.motion.dx;
    let left = dx < 0;
    if dx == 0 {
        snapshot!(g, a = g.nz(0), c = false);
        g.cycles += 15;
        return false;
    }
    g.cycles += timing::platform_direction(left);
    let at_edge = if left {
        g.state.motion.x == 0
    } else {
        g.state.motion.x >= 152
    };
    if at_edge {
        snapshot!(g, a = g.state.motion.x, c = true);
        #[cfg(test)]
        g.nz(g.state.motion.x.wrapping_sub(if left { 1 } else { 152 }));
        g.cycles += 16;
        return true;
    }
    let clear = if left {
        g.state.motion.offset_x >= 2
    } else {
        g.state.motion.offset_x < 5
    };
    if clear {
        snapshot!(g, a = g.state.motion.offset_x, c = false);
        #[cfg(test)]
        g.nz(g
            .state
            .motion
            .offset_x
            .wrapping_sub(if left { 2 } else { 5 }));
        g.cycles += 23;
        return false;
    }
    if g.state.motion.dy == 2 {
        snapshot!(g, a = 2, c = false);
        #[cfg(test)]
        g.nz(0);
        g.cycles += 30;
        return false;
    }
    g.cycles += 21;
    let x = g
        .state
        .motion
        .tile_x
        .wrapping_add_signed(if left { -1 } else { 1 });
    let height = g
        .state
        .motion
        .offset_y
        .wrapping_add_signed(g.state.motion.dy);
    let y = super::Board::side_row(g.state.motion.tile_y, height);
    g.cycles += timing::platform_height(height);
    snapshot!(g, a = height, x = x, y = y);
    let tile = at_site!(g, sites::SIDE_LOW[usize::from(left)], probe(g, x, y));
    g.cycles += 18;
    #[cfg(test)]
    {
        g.nz(g.a.wrapping_sub(1));
        g.c = g.a == 1;
    }
    if tile == Tile::Platform {
        g.cycles += 1;
        return true;
    }
    snapshot!(g, a = g.nz(g.state.motion.dy as u8));
    g.cycles += 5;
    if g.state.motion.dy >= 0 {
        g.cycles += 1;
        return false;
    }
    snapshot!(g, x = x, y = y.wrapping_add(1));
    let tile = at_site!(
        g,
        sites::SIDE_HIGH[usize::from(left)],
        probe(g, x, y.wrapping_add(1))
    );
    #[cfg(test)]
    {
        g.nz(g.a.wrapping_sub(1));
        g.c = g.a == 1;
    }
    g.cycles += 17
        + if tile == Tile::Platform {
            1
        } else if left {
            3
        } else {
            0
        };
    tile == Tile::Platform
}

/// Remove an object from the board and toggle its image off.
pub(super) fn erase_pickup(g: &mut Game, kind: Pickup, x: u8, y: u8) {
    #[cfg(test)]
    let address = sites::ERASE_ITEM[usize::from(kind == Pickup::Grain)];

    #[cfg(test)]
    {
        g.push(x);
        g.a = 0;
    }
    traced!(address, store_tile(g, x, y, Tile::Empty));
    g.state.colour = kind.colour();
    #[cfg(test)]
    {
        g.pop();
        g.x = x;
        g.a = kind.sprite().code();
    }
    traced!(address + 11, draw_tile(g, x, y, kind.sprite()));
    g.cycles += 38;
}
/// Toggle the current player pose at its game coordinates.
pub(super) fn draw_player(g: &mut Game) {
    g.cycles += 35;
    at_site!(
        g,
        sites::DRAW_PLAYER_SITE_DRAW_CHARACTER,
        draw_character(
            g,
            g.state.player_sprite(),
            g.state.motion.x,
            g.state.motion.y
        )
    );
}
/// Toggle the duck at its current wing phase.
pub(super) fn draw_bird(g: &mut Game) {
    g.cycles += 39;
    snapshot!(g, a = g.a.wrapping_add(15));
    at_site!(
        g,
        sites::DRAW_BIRD_SITE_DRAW_CHARACTER,
        draw_character(
            g,
            g.state.duck.pose().sprite(),
            g.state.duck.x,
            g.state.duck.y
        )
    );
}
/// Resolve the character image and packed screen origin.
fn draw_character(g: &mut Game, sprite: SpriteId, x: u8, y: u8) {
    #[cfg(test)]
    let call = g.trace_site;
    g.state.colour = SpriteColour::ALT_YELLOW;
    let image = traced!(call, select_sprite(g, sprite));
    snapshot!(g, x = x, y = y);
    let position = traced!(call + 7, pixel_position(g, x, y));
    traced!(call + 10, xor_sprite(g, position, image, g.state.colour));
}

// The pecking frame extends eight pixels to the left.
/// Account for the left-extending feeding pose when toggling a hen.
pub(super) fn draw_hen(g: &mut Game, index: usize) {
    let hen = g.state.hen(index);
    let frame = hen.pose.sprite();
    g.state.colour = SpriteColour::CYAN;
    #[cfg(test)]
    {
        g.a = frame.code();
        g.push(frame.code());
    }
    let image = traced!(sites::DRAW_HEN_TO_SELECT_SPRITE, select_sprite(g, frame));
    #[cfg(test)]
    g.pop();
    let peck = hen.pose.extends_left();
    let x = if peck { hen.x.wrapping_sub(8) } else { hen.x };
    snapshot!(g, x = x, y = hen.y);
    let position = traced!(
        sites::DRAW_HEN_TO_PIXEL_POSITION,
        pixel_position(g, x, hen.y)
    );
    traced!(
        sites::DRAW_HEN_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
    g.cycles += 64 + if peck { 6 } else { 1 };
}

/// Toggle one platform at the supplied height.
pub(super) fn draw_lift(g: &mut Game, height: u8) {
    #[cfg(test)]
    let call = g.trace_site;
    snapshot!(g, a = 5);
    let image = traced!(call, select_sprite(g, super::super::assets::SpriteId::LIFT));
    snapshot!(g, x = g.state.lift.x, y = height);
    let position = traced!(call + 7, pixel_position(g, g.state.lift.x, height));
    traced!(call + 10, xor_sprite(g, position, image, g.state.colour));
}

/// Erase, advance and redraw only the platform due this turn.
pub(super) fn animate_lift(g: &mut Game) {
    snapshot!(g, a = g.nz(g.state.lifts));
    g.cycles += 11;
    if !g.state.has_lift() {
        g.cycles += 1;
        return;
    }
    let slot = g.state.lift.moving_slot();
    let second = slot == 1;
    let (next, reset) = g.state.lift.next_height();
    g.state.colour = SpriteColour::YELLOW;
    #[cfg(test)]
    let mut calls = sites::LIFT_UPDATE.into_iter();
    for height in [g.state.lift.y[slot], next] {
        #[cfg(test)]
        let call = calls.next().unwrap();
        #[cfg(test)]
        {
            g.state.value = height;
        }
        at_site!(g, call, draw_lift(g, height));
    }
    snapshot!(g, a = g.nz(!g.state.lift.second));
    g.state.lift.advance(next);
    g.cycles += timing::lift_step(second, reset);
}

// Every eighth update moves the duck. The halfway slot advances the
// countdown, and the remaining slots rotate through the hens.
/// Consume a schedule slot even when the selected hen is absent.
pub(super) fn update_birds(g: &mut Game) {
    match g.state.schedule.advance() {
        Update::Duck => {
            g.cycles += 20;
            move_duck(g);
        }
        Update::Clock => {
            g.cycles += 20;
            snapshot!(g, c = true);
            advance_clock(g);
        }
        Update::Hen { index, restarted } => {
            g.cycles += 21;
            snapshot!(g, a = g.state.schedule.tick());
            snapshot!(g, x = index);
            g.cycles += if restarted { 21 } else { 16 };
            if index >= g.state.hen_count {
                #[cfg(test)]
                {
                    g.nz(index.wrapping_sub(g.state.hen_count));
                    g.c = true;
                }
                g.cycles += 6;
                return;
            }
            #[cfg(test)]
            {
                g.state.index = index;
            }
            g.cycles += 1;
            move_hen(g, usize::from(index));
        }
    }
}

/// Accelerate each axis toward the target within the speed limit and reflect at bounds.
fn steer_duck(g: &mut Game, right: bool, up: bool) {
    const MAX_SPEED: i16 = 5;
    const LOWER_BOUND: u8 = 40;
    const RIGHT_BOUND: u8 = 144;
    for (axis, positive) in [(&mut g.state.duck.dx, right), (&mut g.state.duck.dy, up)] {
        let proposed = i16::from(*axis) + if positive { 1 } else { -1 };
        if (-MAX_SPEED..=MAX_SPEED).contains(&proposed) {
            *axis = i8::try_from(proposed).expect("speed limited to five");
            g.cycles += 1;
        } else {
            g.cycles += 5;
        }
    }
    for (bounce, axis) in [
        (
            g.state.duck.y.wrapping_add_signed(g.state.duck.dy) < LOWER_BOUND,
            &mut g.state.duck.dy,
        ),
        (
            g.state.duck.x.wrapping_add_signed(g.state.duck.dx) >= RIGHT_BOUND,
            &mut g.state.duck.dx,
        ),
    ] {
        if bounce {
            *axis = axis.checked_neg().unwrap_or(i8::MIN);
            g.cycles += 25;
        } else {
            g.cycles += 13;
        }
    }
}

/// Update pursuit when released and refresh the duck animation.
fn move_duck(g: &mut Game) {
    let mut right = g.state.duck.pose().faces_right();
    g.cycles += 13;
    if g.state.duck.released() {
        right = g.state.duck.x.wrapping_add(4) < g.state.motion.x;
        let up = g.state.motion.y.wrapping_add(4) >= g.state.duck.y;
        g.cycles += timing::duck_pursuit(right, up);
        steer_duck(g, right, up);
    } else {
        g.cycles += 1;
    }
    #[cfg(test)]
    {
        g.state.work[0] = if right { 0 } else { 2 };
    }
    snapshot!(g, a = g.state.duck.pose);
    traced!(sites::MOVE_DUCK_TO_DRAW_BIRD, draw_bird(g));
    g.state.duck.advance(right);
    snapshot!(g, a = g.state.duck.pose);
    traced!(sites::MOVE_DUCK_TO_DRAW_BIRD_2, draw_bird(g));
    g.cycles += 56;
}

/// Bit set of legal paths at a junction.
#[derive(Clone, Copy, Default)]
struct Directions(u8);

impl Directions {
    /// Include a reachable direction.
    const fn insert(&mut self, direction: Direction) {
        self.0 |= direction as u8;
    }
    /// Exclude a route from random selection.
    const fn remove(&mut self, direction: Direction) {
        self.0 &= !(direction as u8);
    }
    /// Intersect choices with a random byte.
    const fn sample(self, byte: u8) -> Self {
        Self(self.0 & byte)
    }
}

/// Charge the original bit scan and accept exactly one choice.
fn unique_direction(g: &mut Game, mask: Directions) -> Option<Direction> {
    #[cfg(test)]
    let _call = g.trace_site;
    #[cfg(test)]
    {
        g.call(_call);
        g.sp = g.sp.wrapping_add(2);
    }
    g.cycles += timing::direction_scan(mask.0);
    snapshot!(g, c = true);
    Direction::from_bit(mask.0)
}

/// Prefer forced paths, filter reversal and retry random masks until unique.
fn select_direction(g: &mut Game, mut options: Directions, current: Direction) -> Direction {
    if let Some(direction) = at_site!(
        g,
        sites::SELECT_DIRECTION_SITE_UNIQUE_DIRECTION,
        unique_direction(g, options)
    ) {
        g.cycles += 14;
        return direction;
    }
    // At a junction the hen may turn, but cannot double back.
    options.remove(current.opposite());
    g.cycles += timing::filter_reverse(current);
    if let Some(direction) = at_site!(
        g,
        sites::SELECT_DIRECTION_SITE_UNIQUE_DIRECTION_2,
        unique_direction(g, options)
    ) {
        g.cycles += 14;
        return direction;
    }
    #[cfg(test)]
    {
        g.state.work[3] = options.0;
    }
    g.cycles += 7;
    // Rejected draws still advance the shared random sequence.
    loop {
        let choice = options.sample(traced!(
            sites::SELECT_DIRECTION_TO_RANDOM_BYTE,
            random_byte(g)
        ));
        g.cycles += 25;
        if let Some(direction) = at_site!(
            g,
            sites::SELECT_DIRECTION_SITE_UNIQUE_DIRECTION_3,
            unique_direction(g, choice)
        ) {
            g.cycles += 11;
            return direction;
        }
        g.cycles += 1;
    }
}

/// Probe neighbours and enter the feeding sequence for adjacent grain.
fn choose_direction(g: &mut Game, mut hen: Hen) -> Hen {
    let (x, y) = (hen.col, hen.row);
    #[cfg(test)]
    {
        g.state.work[0] = x;
        g.state.work[1] = y;
    }
    let mut mask = Directions::default();
    for (dx, dy, direction) in [
        (-1, -1, Direction::Left),
        (1, -1, Direction::Right),
        (0, -1, Direction::Down),
        (0, 2, Direction::Up),
    ] {
        let tile = at_site!(
            g,
            sites::hen_probe(direction),
            probe(g, x.wrapping_add_signed(dx), y.wrapping_add_signed(dy))
        );
        let accessible = if direction.horizontal() {
            tile.platform()
        } else {
            tile.ladder()
        };
        if accessible {
            mask.insert(direction);
        }
        g.cycles += timing::direction_probe(direction, accessible);
    }
    g.cycles += 107;
    let direction = select_direction(g, mask, hen.direction);
    #[cfg(test)]
    {
        g.state.work[2] = direction as u8;
    }
    hen.direction = direction;
    g.cycles += 11;
    if !direction.horizontal() {
        g.cycles += 1;
        return hen;
    }
    let left = direction == Direction::Left;
    g.cycles += if left { 21 } else { 19 };
    let tile = if left {
        at_site!(
            g,
            sites::CHOOSE_DIRECTION_SITE_PROBE,
            probe(g, x.wrapping_sub(1), y)
        )
    } else {
        at_site!(
            g,
            sites::CHOOSE_DIRECTION_SITE_PROBE_2,
            probe(g, x.wrapping_add(1), y)
        )
    };
    if let Tile::Item(Pickup::Grain, _) = tile {
        hen.phase = HenPhase::LowerHead;
        g.cycles += 17;
    } else {
        g.cycles += 5;
    }
    hen
}

/// Run one movement or peck phase, recording grain removed by a hen.
fn move_hen(g: &mut Game, i: usize) {
    let hen = g.state.hen(i);
    let phase = hen.phase;
    g.cycles += 11;
    match phase {
        HenPhase::Choose => {
            g.cycles += 4;
            let selected = choose_direction(g, hen);
            g.state.set_hen(i, selected);
        }
        HenPhase::HalfStep => g.cycles += 3,
        HenPhase::Eat => {
            g.cycles += 53;
            let left = hen.direction == Direction::Left;
            let x = hen.col.wrapping_add_signed(if left { -1 } else { 1 });
            let y = hen.row;
            #[cfg(test)]
            {
                g.state.work[0] = hen.col;
                g.state.work[1] = y;
            }
            #[cfg(test)]
            {
                g.state.work[2] = x;
            }
            g.cycles += if left { 1 } else { 4 };
            let cell = at_site!(g, sites::MOVE_HEN_SITE_PROBE, probe(g, x, y));
            #[cfg(test)]
            {
                g.state.value = cell.byte();
            }
            if let Tile::Item(Pickup::Grain, index) = cell {
                g.state.active_record_mut().collect(Pickup::Grain, index);
                snapshot!(g, x = x, y = y);
                traced!(
                    sites::MOVE_HEN_TO_ERASE_PICKUP,
                    erase_pickup(g, Pickup::Grain, x, y)
                );
                g.cycles += 37;
            } else {
                g.cycles += 1;
            }
        }
        HenPhase::LowerHead | HenPhase::Peck | HenPhase::RaiseHead => g.cycles += 11,
    }
    traced!(sites::MOVE_HEN_TO_DRAW_HEN, draw_hen(g, i));
    let mut hen = g.state.hen(i);
    let direction = hen.direction;
    // Choosing a direction can initiate a peck before the first step.
    let phase = hen.phase;
    g.cycles += 23;
    if matches!(phase, HenPhase::Choose | HenPhase::HalfStep) {
        hen.step();
        g.cycles += timing::hen_step(direction, phase == HenPhase::HalfStep);
        g.state.set_hen(i, hen);
        traced!(sites::MOVE_HEN_TO_DRAW_HEN_2, draw_hen(g, i));
    } else {
        hen.peck();
        g.cycles += timing::hen_peck(direction, hen.phase);
        g.state.set_hen(i, hen);
        traced!(sites::MOVE_HEN_TO_DRAW_HEN_3, draw_hen(g, i));
    }
}

// Collision bounds use the shortest signed displacement in wrapping byte coordinates.
/// Interpret byte subtraction as a signed displacement across wrap.
const fn collision_delta(position: u8, player: u8) -> i8 {
    position.wrapping_sub(player).cast_signed()
}

const VERTICAL_RADIUS: i8 = 14;

/// Test horizontal range before the height probe, retaining loop timing.
fn check_hen_contact(g: &mut Game, hen: Hen, more_hens: bool) {
    const HEN_RADIUS: i8 = 5;
    let dx = collision_delta(hen.x, g.state.motion.x);
    g.cycles += 33 + u64::from(more_hens);
    if (-HEN_RADIUS..=HEN_RADIUS).contains(&dx) {
        let dy = collision_delta(super::probe_height(hen.y, 1), g.state.motion.y);
        g.cycles += 19;
        if (-VERTICAL_RADIUS..=VERTICAL_RADIUS).contains(&dy) {
            g.state.record_death();
            g.cycles += 5;
        } else {
            g.cycles += 1;
        }
    } else {
        g.cycles += 1;
    }
}

/// Test every active hen before the released duck even after a hit.
pub(super) fn collisions(g: &mut Game) {
    let hens = g.state.hen_count;
    g.cycles += if hens == 0 { 6 } else { 10 };
    for index in 0..hens {
        snapshot!(g, x = index);
        let hen = g.state.hen(usize::from(index));
        check_hen_contact(g, hen, index + 1 < hens);
    }
    if hens != 0 {
        #[cfg(test)]
        {
            g.state.counter = hens;
        }
        snapshot!(g, c = true);
    }
    check_duck_contact(g);
}

/// Use the asymmetric horizontal interval and adjusted duck height.
fn check_duck_contact(g: &mut Game) {
    const DUCK_HORIZONTAL: std::ops::RangeInclusive<i8> = -9..=1;
    snapshot!(g, a = g.nz(g.state.duck.free));
    g.cycles += 11;
    if !g.state.duck.released() {
        g.cycles += 1;
        return;
    }
    let dx = collision_delta(g.state.duck.x, g.state.motion.x);
    let dy = collision_delta(super::probe_height(g.state.duck.y, 5), g.state.motion.y);
    // The duck's hitbox extends farther to the left of the player.
    for (distance, bounds, cost) in [
        (dx, DUCK_HORIZONTAL, 20),
        (dy, -VERTICAL_RADIUS..=VERTICAL_RADIUS, 18),
    ] {
        g.cycles += cost;
        #[cfg(test)]
        {
            let width = (bounds.end() - bounds.start() + 1) as u8;
            g.a = distance.wrapping_sub(*bounds.start()) as u8;
            g.c = g.a >= width;
            g.nz(g.a.wrapping_sub(width));
        }
        if !bounds.contains(&distance) {
            g.cycles += 1;
            return;
        }
    }
    g.state.record_death();
    #[cfg(test)]
    g.nz(g.state.dead);
    g.cycles += 5;
}
