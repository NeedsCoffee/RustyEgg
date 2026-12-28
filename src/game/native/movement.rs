//! Player motion uses independent pixel and tile coordinates. Movement completes before a pickup can suspend play.

use super::super::ranking::Award;
use super::Game;
#[cfg(not(test))]
use super::Phase::{self, CollectEgg, CollectGrain, PlayFootstep};
#[cfg(test)]
use super::Phase::{self, *};
use super::Request;
use super::actors::{check_platform, draw_player, erase_pickup};
use super::scores::add_score;
use super::terrain::probe;
use super::timing;
#[cfg(test)]
use super::trace_sites as sites;
use super::{Action, Facing};
use super::{Pickup, Tile};

// Positions and deltas wrap like the BBC's bytes. Cycles drive the frame
// clock and sound offsets, including branches that cross a page boundary.
/// Resolve input and action, commit displacement and test the resulting pickup cell.
pub(super) fn move_player(g: &mut Game) -> Phase {
    let keys = g.state.input;
    (g.state.motion.dx, g.state.motion.dy) = keys.movement();
    let action = g.state.action();
    g.cycles += timing::player_input(action, keys.direction_count());
    let can_jump = matches!(action, Action::Walk | Action::Climb | Action::Ride);
    if can_jump && keys.jump() {
        g.state.motion.age = 0;
        g.state.set_action(Action::Jump);
        g.state.motion.drift = g.state.motion.dx;
        g.cycles += 31;
        face_travel(g);
    } else if can_jump {
        g.cycles += 8;
    }
    match g.state.action() {
        Action::Walk => walk(g),
        Action::Climb => climb(g),
        Action::Ride => ride(g),
        Action::Jump => jump(g),
        Action::Fall => fall(g),
    }
    advance_player(g);
    check_pickup(g)
}

const TILE_SIZE: u8 = super::Board::TILE_SIZE;

/// Wrapped tile position with crossing count for branch timing.
struct TilePosition {
    tile: u8,
    offset: u8,
    crossings: u64,
}

/// Apply a signed delta while preserving wrapped crossing cases.
const fn shifted_tile(tile: u8, offset: u8, delta: i8) -> TilePosition {
    const HALF_RANGE: u8 = 128;
    const AFTER_WRAP: u8 = super::Board::AFTER_WRAP;
    let next = offset.wrapping_add_signed(delta);
    // The first tile past the signed limit counts as two opposing crossings.
    let (tile, crossings) = match next {
        0..TILE_SIZE => (tile, 0),
        TILE_SIZE..HALF_RANGE => (tile.wrapping_add(1), 1),
        HALF_RANGE..AFTER_WRAP => (tile, 2),
        AFTER_WRAP.. => (tile.wrapping_sub(1), 1),
    };
    TilePosition {
        tile,
        offset: next % TILE_SIZE,
        crossings,
    }
}

/// Change facing only when horizontal motion supplies a direction.
fn face_travel(g: &mut Game) {
    if g.state.motion.dx != 0 {
        g.state.face(if g.state.motion.dx < 0 {
            Facing::Left
        } else {
            Facing::Right
        });
        g.cycles += 3;
    } else {
        g.cycles += 1;
    }
}

/// Probe the player column at a relative tile height.
fn player_tile(g: &mut Game, dy: i8) -> Tile {
    #[cfg(test)]
    let call = g.trace_site;
    at_site!(
        g,
        call,
        probe(
            g,
            g.state.motion.tile_x,
            g.state.motion.tile_y.wrapping_add_signed(dy)
        )
    )
}

/// Choose the ladder probe below the feet or above the body.
const fn ladder_offset(down: bool) -> i8 {
    if down { -1 } else { 2 }
}

/// Prioritise aligned ladders, then resolve walls and unsupported edges.
fn walk(g: &mut Game) {
    g.cycles += 5;
    let ladder = if g.state.motion.dy == 0 {
        g.cycles += 1;
        false
    } else if g.state.motion.offset_x != 3 {
        g.cycles += 8;
        false
    } else if g.state.motion.dy < 0 {
        g.cycles += 31;
        let found = at_site!(
            g,
            sites::WALK_SITE_PLAYER_TILE,
            player_tile(g, ladder_offset(true))
        )
        .ladder();
        g.cycles += u64::from(!found);
        found
    } else {
        let found = at_site!(
            g,
            sites::WALK_SITE_PLAYER_TILE_2,
            player_tile(g, ladder_offset(false))
        )
        .ladder();
        g.cycles += 32 + if found { 3 } else { 1 };
        found
    };
    if ladder {
        g.state.motion.dx = 0;
        g.state.set_action(Action::Climb);
        g.cycles += 13;
    } else {
        g.state.motion.dy = 0;
        let TilePosition {
            tile: x,
            offset,
            crossings,
        } = shifted_tile(
            g.state.motion.tile_x,
            g.state.motion.offset_x,
            g.state.motion.dx,
        );
        g.cycles += 41 + crossings;
        if at_site!(
            g,
            sites::WALK_SITE_PROBE,
            probe(g, x, g.state.motion.tile_y.wrapping_sub(1))
        )
        .platform()
        {
            g.cycles += 2;
        } else {
            let right = offset < TILE_SIZE / 2;
            g.state.motion.drift = if right { 1 } else { -1 };
            g.state.motion.age = u8::from(right);
            g.state.set_action(Action::Fall);
            g.cycles += timing::walk_off_edge(right);
        }
        at_site!(g, sites::WALK_SITE_STOP_AT_WALL, stop_at_wall(g));
    }
    g.cycles += 8;
    face_travel(g);
}

/// Cancel horizontal motion when the side probe blocks it.
fn stop_at_wall(g: &mut Game) {
    #[cfg(test)]
    let call = g.trace_site;
    if traced!(call, check_platform(g)) {
        g.state.motion.dx = 0;
        g.cycles += 13;
    } else {
        g.cycles += 9;
    }
}

/// Resolve ladder travel and exits at platform intersections.
fn climb(g: &mut Game) {
    g.cycles += 13;
    if g.state.motion.dx == 0 {
        g.cycles += 1;
    } else if g.state.motion.offset_y != 0 {
        g.cycles += 6;
    } else {
        g.cycles += 23;
        if at_site!(g, sites::CLIMB_SITE_PLAYER_TILE, player_tile(g, -1)).platform() {
            g.state.motion.dy = 0;
            g.state.set_action(Action::Walk);
            g.state.face(Facing::Front);
            g.cycles += 13;
            return;
        }
        g.cycles += 1;
    }
    g.state.motion.dx = 0;
    g.state.face(Facing::Front);
    g.cycles += 10;
    if g.state.motion.dy == 0 {
        g.cycles += 1;
        return;
    }
    if g.state.motion.offset_y != 0 {
        g.cycles += 6;
        return;
    }
    let down = g.state.motion.dy < 0;
    g.cycles += 14 + if down { 15 } else { 16 };
    let tile = at_site!(
        g,
        sites::CLIMB[usize::from(down)],
        player_tile(g, ladder_offset(down))
    );
    if tile.ladder() {
        g.cycles += 1;
    } else {
        g.state.motion.dy = 0;
        g.cycles += if down { 3 } else { 6 };
    }
}

/// Attempt to catch a ladder during a jump using the original vertical input.
fn grab_ladder(g: &mut Game, vertical_input: i8) -> bool {
    g.cycles += 12;
    if g.state
        .motion
        .offset_x
        .wrapping_add_signed(g.state.motion.dx)
        != 3
    {
        g.cycles += 2;
        return false;
    }
    g.cycles += 5;
    if vertical_input == 0 {
        g.cycles += 2;
        return false;
    }
    let down = vertical_input < 0;
    if down {
        g.cycles += 19;
        if !at_site!(g, sites::GRAB_LADDER_SITE_PLAYER_TILE, player_tile(g, 0)).ladder() {
            g.cycles += 2;
            return false;
        }
        g.cycles += 18;
        if !at_site!(g, sites::GRAB_LADDER_SITE_PLAYER_TILE_2, player_tile(g, 1)).ladder() {
            g.cycles += 1;
            return false;
        }
    } else {
        g.cycles += 20;
        if at_site!(g, sites::GRAB_LADDER_SITE_PLAYER_TILE_3, player_tile(g, 1)).ladder() {
            g.cycles += 1;
        } else {
            let high = g.state.motion.offset_y >= 4;
            g.cycles += timing::ladder_retry(high);
            if !at_site!(
                g,
                sites::GRAB_LADDER_SITE_PLAYER_TILE_4,
                player_tile(g, 1 + i8::from(high))
            )
            .ladder()
            {
                g.cycles += 2;
                return false;
            }
        }
    }
    g.state.set_action(Action::Climb);
    g.cycles += 17;
    if g.state
        .motion
        .offset_y
        .wrapping_add_signed(g.state.motion.dy)
        & 1
        != 0
    {
        g.state.motion.dy = g.state.motion.dy.wrapping_add(if down { -1 } else { 1 });
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
    true
}

/// Distance in game pixels from the sprite origin to the foot probe.
pub(super) const FOOT_OFFSET: u8 = 17;
// Jumps turn down here, but riding a lift into this height is fatal.
const CEILING: u8 = 220;
const LIFT_SPAN: u8 = 10;
/// Distinguish jump and fall landing probes.
#[derive(PartialEq, Clone, Copy)]
enum Landing {
    Jump,
    Fall,
}

/// Test the crossed surface and align the player on contact.
fn land(g: &mut Game, from: Landing) {
    let jumping = from == Landing::Jump;
    let h = g
        .state
        .motion
        .dy
        .wrapping_add_unsigned(g.state.motion.offset_y);
    g.cycles += 10;
    let floor = match h {
        0 => {
            g.cycles += 19;
            at_site!(
                g,
                sites::LAND_ALIGNED[usize::from(jumping)],
                player_tile(g, -1)
            )
        }
        ..0 => {
            g.cycles += 20;
            at_site!(
                g,
                sites::LAND_BELOW[usize::from(jumping)],
                player_tile(g, -1)
            )
        }
        _ => {
            g.cycles += 3;
            if !jumping {
                return;
            }
            g.cycles += 4;
            if h != TILE_SIZE.cast_signed() {
                g.cycles += 1;
                return;
            }
            g.cycles += 16;
            at_site!(g, sites::LAND_SITE_PLAYER_TILE, player_tile(g, 0))
        }
    };
    if !floor.platform() {
        g.cycles += 1;
        return;
    }
    g.state.set_action(Action::Walk);
    if h < 0 {
        g.state.motion.dy = g.state.motion.offset_y.cast_signed().wrapping_neg();
        g.cycles += 18;
    } else {
        g.cycles += if jumping { 8 } else { 5 };
    }
}

/// Check horizontal overlap with the lift span and charge the action-specific branch.
fn over_lift(g: &mut Game, action: Action) -> bool {
    let left = g.state.lift.x.wrapping_sub(1);
    g.cycles += 12;
    if left >= g.state.motion.x {
        g.cycles += 1;
        return false;
    }
    let over = left.wrapping_add(LIFT_SPAN) >= g.state.motion.x;
    g.cycles += 7 + u64::from(over != (action == Action::Jump));
    over
}

/// Try both lift heights in order and compensate for the platform moving this frame.
fn board_lift(g: &mut Game) -> bool {
    g.cycles += 5;
    if !g.state.has_lift() {
        g.cycles += 1;
        return false;
    }
    if !over_lift(g, Action::Jump) {
        return false;
    }
    let feet = g.state.motion.y.wrapping_sub(FOOT_OFFSET);
    let target = super::probe_height(g.state.motion.y, FOOT_OFFSET)
        .wrapping_sub(2)
        .wrapping_add_signed(g.state.motion.dy);
    #[cfg(test)]
    {
        g.state.work[0] = feet;
        g.state.work[1] = target;
    }
    for (slot, charge) in [(0, 28), (1, 8)] {
        let y = g.state.lift.y[slot];
        g.cycles += charge;
        match y.cmp(&feet) {
            std::cmp::Ordering::Equal => g.cycles += 1,
            std::cmp::Ordering::Greater => {
                g.cycles += 3;
                continue;
            }
            std::cmp::Ordering::Less => {
                g.cycles += 7;
                if y < target {
                    g.cycles += 1;
                    continue;
                }
            }
        }
        let moving = slot == g.state.lift.moving_slot();
        g.cycles += timing::lift_contact(slot, moving);
        g.state.motion.dy = y
            .wrapping_sub(feet)
            .wrapping_add(1 + u8::from(moving))
            .cast_signed();
        g.state.motion.age = 0;
        g.state.set_action(Action::Ride);
        return true;
    }
    false
}

/// Use age-based vertical speed, then resolve ladder, landing, lift and wall bounce.
fn jump(g: &mut Game) {
    g.state.motion.dx = g.state.motion.drift;
    let vertical_input = g.state.motion.dy;
    #[cfg(test)]
    {
        g.state.value = g.state.motion.dy as u8;
    }
    let drop = g.state.motion.age / 4;
    g.state.motion.dy = 2 - i8::try_from(drop.min(6)).expect("capped jump speed");
    g.state.motion.age = g.state.motion.age.wrapping_add(1);
    g.cycles += 47 + if drop < 6 { 1 } else { 2 };
    if g.state.motion.y >= CEILING {
        g.state.motion.dy = -1;
        g.state.motion.age = 12;
        g.cycles += 13;
    } else {
        g.cycles += 1;
        if grab_ladder(g, vertical_input) {
            g.cycles += 3;
            return;
        }
        land(g, Landing::Jump);
    }
    if board_lift(g) {
        return;
    }
    let blocked = traced!(sites::JUMP_TO_CHECK_PLATFORM, check_platform(g));
    g.cycles += 8;
    if blocked {
        g.state.motion.dx = g.state.motion.dx.wrapping_neg();
        g.state.motion.drift = g.state.motion.dx;
        g.cycles += 13;
    } else {
        g.cycles += 1;
    }
}

/// Retain initial drift briefly before accelerating straight down.
fn fall(g: &mut Game) {
    g.state.motion.age = g.state.motion.age.wrapping_add(1);
    g.cycles += 15;
    if g.state.motion.age < 4 {
        g.state.motion.dx = g.state.motion.drift;
        g.state.motion.dy = -1;
        g.cycles += 14;
    } else {
        let speed = g.state.motion.age / 4;
        g.state.motion.dx = 0;
        g.state.motion.dy = -1 - i8::try_from(speed.min(3)).expect("capped fall speed");
        g.cycles += 22 + if speed < 4 { 1 } else { 2 };
    }
    land(g, Landing::Fall);
}

/// Keep rising on the step that leaves a lift and mark ceiling contact fatal.
fn ride(g: &mut Game) {
    if !over_lift(g, Action::Ride) {
        g.state.motion.age = 0;
        g.state.motion.drift = 0;
        g.state.set_action(Action::Fall);
        g.cycles += 13;
    }
    g.state.motion.dy = 1;
    g.cycles += 17;
    face_travel(g);
    at_site!(g, sites::RIDE_SITE_STOP_AT_WALL, stop_at_wall(g));
    if g.state.motion.y >= CEILING {
        g.state.record_death();
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
}

impl super::super::state::PlayerMotion {
    /// Advance both coordinate representations and return the combined timing cost.
    const fn advance(&mut self) -> u64 {
        /// Update one wrapped pixel and its tile and offset together.
        const fn advance_axis(pixel: &mut u8, tile: &mut u8, offset: &mut u8, delta: i8) -> u64 {
            *pixel = pixel.wrapping_add_signed(delta);
            let next = shifted_tile(*tile, *offset, delta);
            *offset = next.offset;
            *tile = next.tile;
            2 + 4 * next.crossings
        }

        let player = self;
        let horizontal = advance_axis(
            &mut player.x,
            &mut player.tile_x,
            &mut player.offset_x,
            player.dx,
        );
        let vertical = advance_axis(
            &mut player.y,
            &mut player.tile_y,
            &mut player.offset_y,
            player.dy,
        );
        horizontal + vertical
    }
}

/// XOR the old pose away, move and draw the new stride.
fn advance_player(g: &mut Game) {
    snapshot!(g, a = g.state.player_sprite().code());
    traced!(sites::ADVANCE_PLAYER_TO_DRAW_PLAYER, draw_player(g));
    g.cycles += 76;
    g.cycles += g.state.motion.advance();
    let facing = g.state.facing();
    let offset = match facing {
        Facing::Front => g.state.motion.offset_y,
        Facing::Right | Facing::Left => g.state.motion.offset_x,
    };
    #[cfg(test)]
    {
        g.state.index = super::PlayerPose::at(facing, offset, false).sprite().code();
        g.state.value = 2;
    }
    let climbing = g.state.action() == Action::Climb;
    let moving = if climbing {
        g.state.motion.dy
    } else {
        g.state.motion.dx
    } != 0;
    g.cycles += timing::player_pose(facing, offset, climbing, moving);
    let pose = super::PlayerPose::at(facing, offset, moving);
    snapshot!(g, a = pose.sprite().code());
    g.state.set_pose(pose);
    traced!(sites::ADVANCE_AXIS_TO_DRAW_PLAYER, draw_player(g));
}

/// Count an egg before requesting sound, leaving the item in place until admission.
fn check_pickup(g: &mut Game) -> Phase {
    snapshot!(g, a = g.state.motion.offset_y);
    let (x, y) = g.state.pickup_position();
    #[cfg(test)]
    {
        g.state.value = y;
    }
    let cell = at_site!(g, sites::CHECK_PICKUP_SITE_PROBE, probe(g, x, y));
    #[cfg(test)]
    {
        g.state.index = cell.byte();
    }
    g.cycles += 31;
    let Tile::Item(kind, _) = cell else {
        snapshot!(g, a = g.nz(0));
        g.cycles += 7;
        return g.transition(PlayFootstep, 0);
    };
    let grain = kind == Pickup::Grain;
    if !grain {
        g.state.eggs = g.state.eggs.wrapping_sub(1);
    }
    let note = super::sound::pickup_note(kind);
    #[cfg(test)]
    {
        g.state.pickup_note[4] = note.pitch;
    }
    let operation = Request::Sound(note);
    snapshot!(g, x = 168, y = 12, a = g.nz(7));
    g.cycles += if grain { 23 } else { 27 };
    super::requests::await_host(
        g,
        operation,
        if grain { CollectGrain } else { CollectEgg },
        0,
    )
}

/// Resume after sound admission to record removal, erase the item and award points.
pub(super) fn collect(g: &mut Game) -> Phase {
    let (x, y) = g.state.pickup_position();
    let Tile::Item(kind, index) = g.state.board.tile(x, y) else {
        unreachable!("pickup remains on the board until its sound completes")
    };
    g.state.active_record_mut().collect(kind, index);
    snapshot!(g, x = x, y = g.state.value);
    g.cycles += 37;
    if kind == Pickup::Grain {
        traced!(sites::COLLECT_TO_ERASE_PICKUP, erase_pickup(g, kind, x, y));
        snapshot!(g, a = 5, x = 6);
        traced!(sites::COLLECT_TO_ADD_SCORE, add_score(g, Award::Grain));
        snapshot!(g, a = g.nz(20));
        g.state.freeze = 20;
        g.cycles += 21;
    } else {
        traced!(
            sites::COLLECT_TO_ERASE_PICKUP_2,
            erase_pickup(g, kind, x, y)
        );
        let points = g.state.level / 4 + 1;
        snapshot!(g, a = points.min(10), x = 5);
        traced!(
            sites::COLLECT_TO_ADD_SCORE_2,
            add_score(
                g,
                Award::Egg {
                    level: g.state.level
                }
            )
        );
        g.cycles += 32 + if points < 10 { 1 } else { 2 };
    }
    g.transition(PlayFootstep, 0)
}
