use super::Action;
use super::Game;
use super::Note;
use super::Phase::{self, *};
use super::Request;
use super::actors::{check_platform, draw_player, erase_pickup, probe};
use super::scores::add_score;
use super::timing;
use super::{Pickup, Tile};

const RIGHT: u8 = 1;
const LEFT: u8 = 2;
const DOWN: u8 = 4;
const UP: u8 = 8;
const JUMP: u8 = 16;

// Positions and deltas wrap like the BBC's bytes. Cycles drive the frame
// clock and sound offsets, including branches that cross a page boundary.
pub(super) fn move_player(g: &mut Game) -> Phase {
    let keys = g.state.input;
    let pressed = |mask| i8::from(keys & mask != 0);
    g.state.dx = pressed(RIGHT) - pressed(LEFT);
    g.state.dy = 2 * (pressed(UP) - pressed(DOWN));
    let action = g.state.action();
    g.cycles += timing::player_input(action, keys & (RIGHT | LEFT | DOWN | UP));
    let can_jump = matches!(action, Action::Walk | Action::Climb | Action::Ride);
    if can_jump && keys & JUMP != 0 {
        g.state.age = 0;
        g.state.set_action(Action::Jump);
        g.state.drift = g.state.dx;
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
// Both crossings count towards timing for wrapped offsets 128..=135,
// even though their effects on the tile cancel.
fn shifted_tile(tile: u8, offset: u8) -> (u8, u64) {
    match offset {
        0..=7 => (tile, 0),
        8..=127 => (tile.wrapping_add(1), 1),
        128..=135 => (tile, 2),
        _ => (tile.wrapping_sub(1), 1),
    }
}

fn face_travel(g: &mut Game) {
    if g.state.dx != 0 {
        g.state.facing = g.state.dx;
        g.cycles += 3;
    } else {
        g.cycles += 1;
    }
}

fn player_tile(g: &mut Game, #[cfg(test)] call: u16, dy: i8) -> Tile {
    probe(
        g,
        #[cfg(test)]
        call,
        g.state.tile_x,
        g.state.tile_y.wrapping_add_signed(dy),
    )
}

fn walk(g: &mut Game) {
    g.cycles += 5;
    let ladder = if g.state.dy == 0 {
        g.cycles += 1;
        false
    } else if g.state.offset_x != 3 {
        g.cycles += 8;
        false
    } else if g.state.dy < 0 {
        g.cycles += 31;
        let found = player_tile(
            g,
            #[cfg(test)]
            7880,
            -1,
        )
        .ladder();
        g.cycles += u64::from(!found);
        found
    } else {
        let found = player_tile(
            g,
            #[cfg(test)]
            7866,
            2,
        )
        .ladder();
        g.cycles += 32 + if found { 3 } else { 1 };
        found
    };
    if ladder {
        g.state.dx = 0;
        g.state.set_action(Action::Climb);
        g.cycles += 13;
    } else {
        g.state.dy = 0;
        let offset = g.state.offset_x.wrapping_add_signed(g.state.dx);
        let (x, crossings) = shifted_tile(g.state.tile_x, offset);
        g.cycles += 41 + crossings;
        if !probe(
            g,
            #[cfg(test)]
            7922,
            x,
            g.state.tile_y.wrapping_sub(1),
        )
        .platform()
        {
            let right = offset & 7 < 4;
            g.state.drift = if right { 1 } else { -1 };
            g.state.age = u8::from(right);
            g.state.set_action(Action::Fall);
            g.cycles += 29 + if right { 4 } else { 1 };
        } else {
            g.cycles += 2;
        }
        stop_at_wall(
            g,
            #[cfg(test)]
            7954,
        );
    }
    g.cycles += 8;
    face_travel(g);
}

fn stop_at_wall(g: &mut Game, #[cfg(test)] call: u16) {
    if traced!(call, check_platform(g)) {
        g.state.dx = 0;
        g.cycles += 13;
    } else {
        g.cycles += 9;
    }
}
fn climb(g: &mut Game) {
    g.cycles += 13;
    if g.state.dx == 0 {
        g.cycles += 1;
    } else if g.state.offset_y != 0 {
        g.cycles += 6;
    } else {
        g.cycles += 23;
        if player_tile(
            g,
            #[cfg(test)]
            7994,
            -1,
        )
        .platform()
        {
            g.state.dy = 0;
            g.state.set_action(Action::Walk);
            g.state.facing = 0;
            g.cycles += 13;
            return;
        }
        g.cycles += 1;
    }
    g.state.dx = 0;
    g.state.facing = 0;
    g.cycles += 10;
    if g.state.dy == 0 {
        g.cycles += 1;
        return;
    }
    if g.state.offset_y != 0 {
        g.cycles += 6;
        return;
    }
    let down = g.state.dy < 0;
    g.cycles += 14 + if down { 15 } else { 16 };
    let tile = if down {
        player_tile(
            g,
            #[cfg(test)]
            8051,
            -1,
        )
    } else {
        player_tile(
            g,
            #[cfg(test)]
            8034,
            2,
        )
    };
    if !tile.ladder() {
        g.state.dy = 0;
        g.cycles += if down { 3 } else { 6 };
    } else {
        g.cycles += 1;
    }
}

fn grab_ladder(g: &mut Game, vertical_input: i8) -> bool {
    g.cycles += 12;
    if g.state.offset_x.wrapping_add_signed(g.state.dx) != 3 {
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
        if !player_tile(
            g,
            #[cfg(test)]
            8179,
            0,
        )
        .ladder()
        {
            g.cycles += 2;
            return false;
        }
        g.cycles += 18;
        if !player_tile(
            g,
            #[cfg(test)]
            8191,
            1,
        )
        .ladder()
        {
            g.cycles += 1;
            return false;
        }
    } else {
        g.cycles += 20;
        if player_tile(
            g,
            #[cfg(test)]
            8131,
            1,
        )
        .ladder()
        {
            g.cycles += 1;
        } else {
            let high = g.state.offset_y >= 4;
            g.cycles += 25 + if high { 2 } else { 1 };
            if !player_tile(
                g,
                #[cfg(test)]
                8150,
                1 + i8::from(high),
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
    if g.state.offset_y.wrapping_add_signed(g.state.dy) & 1 != 0 {
        g.state.dy = g.state.dy.wrapping_add(if down { -1 } else { 1 });
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
    true
}

fn land(g: &mut Game, jumping: bool) {
    let h = g.state.dy.wrapping_add_unsigned(g.state.offset_y);
    g.cycles += 10;
    let floor = if h == 0 {
        g.cycles += 19;
        player_tile(
            g,
            #[cfg(test)]
            if jumping { 8256 } else { 8498 },
            -1,
        )
    } else if h < 0 {
        g.cycles += 20;
        player_tile(
            g,
            #[cfg(test)]
            if jumping { 8230 } else { 8472 },
            -1,
        )
    } else {
        g.cycles += 3;
        if !jumping {
            return;
        }
        g.cycles += 4;
        if h != 8 {
            g.cycles += 1;
            return;
        }
        g.cycles += 16;
        player_tile(
            g,
            #[cfg(test)]
            8278,
            0,
        )
    };
    if !floor.platform() {
        g.cycles += 1;
        return;
    }
    g.state.set_action(Action::Walk);
    if h < 0 {
        g.state.dy = (g.state.offset_y as i8).wrapping_neg();
        g.cycles += 18;
    } else {
        g.cycles += if jumping { 8 } else { 5 };
    }
}

fn over_lift(g: &mut Game, jumping: bool) -> bool {
    let left = g.state.lift_x.wrapping_sub(1);
    g.cycles += 12;
    if left >= g.state.x {
        g.cycles += 1;
        return false;
    }
    let over = left.wrapping_add(10) >= g.state.x;
    g.cycles += 7 + u64::from(over != jumping);
    over
}
fn board_lift(g: &mut Game) -> bool {
    g.cycles += 5;
    if !g.state.has_lift() {
        g.cycles += 1;
        return false;
    }
    if !over_lift(g, true) {
        return false;
    }
    let feet = g.state.y.wrapping_sub(17);
    let target = super::probe_height(g.state.y, 17)
        .wrapping_sub(2)
        .wrapping_add_signed(g.state.dy);
    #[cfg(test)]
    {
        g.state.work[0] = feet;
        g.state.work[1] = target;
    }
    for (slot, charge) in [(0, 28), (1, 8)] {
        let y = g.state.lift_y[slot];
        g.cycles += charge;
        if y == feet {
            g.cycles += 1;
        } else if y > feet {
            g.cycles += 3;
            continue;
        } else {
            g.cycles += 7;
            if y < target {
                g.cycles += 1;
                continue;
            }
        }
        let moving = slot == g.state.moving_lift();
        g.cycles += 30 + if moving { 4 } else { 1 } + if slot == 0 { 3 } else { 0 };
        g.state.dy = y.wrapping_sub(feet).wrapping_add(1 + u8::from(moving)) as i8;
        g.state.age = 0;
        g.state.set_action(Action::Ride);
        return true;
    }
    false
}
fn jump(g: &mut Game) {
    g.state.dx = g.state.drift;
    let vertical_input = g.state.dy;
    #[cfg(test)]
    {
        g.state.value = g.state.dy as u8;
    }
    let drop = g.state.age / 4;
    g.state.dy = 2 - drop.min(6) as i8;
    g.state.age = g.state.age.wrapping_add(1);
    g.cycles += 47 + if drop < 6 { 1 } else { 2 };
    if g.state.y >= 220 {
        g.state.dy = -1;
        g.state.age = 12;
        g.cycles += 13;
    } else {
        g.cycles += 1;
        if grab_ladder(g, vertical_input) {
            g.cycles += 3;
            return;
        }
        land(g, true);
    }
    if board_lift(g) {
        return;
    }
    let blocked = traced!(8385, check_platform(g));
    g.cycles += 8;
    if blocked {
        g.state.dx = g.state.dx.wrapping_neg();
        g.state.drift = g.state.dx;
        g.cycles += 13;
    } else {
        g.cycles += 1;
    }
}
fn fall(g: &mut Game) {
    g.state.age = g.state.age.wrapping_add(1);
    g.cycles += 15;
    if g.state.age < 4 {
        g.state.dx = g.state.drift;
        g.state.dy = -1;
        g.cycles += 14;
    } else {
        let speed = g.state.age / 4;
        g.state.dx = 0;
        g.state.dy = -1 - speed.min(3) as i8;
        g.cycles += 22 + if speed < 4 { 1 } else { 2 };
    }
    land(g, false);
}
fn ride(g: &mut Game) {
    if !over_lift(g, false) {
        g.state.age = 0;
        g.state.drift = 0;
        g.state.set_action(Action::Fall);
        g.cycles += 13;
    }
    g.state.dy = 1;
    g.cycles += 17;
    face_travel(g);
    stop_at_wall(
        g,
        #[cfg(test)]
        8556,
    );
    if g.state.y >= 220 {
        g.state.record_death();
        g.cycles += 5;
    } else {
        g.cycles += 1;
    }
}

fn advance_player(g: &mut Game) {
    snapshot!(g, a = g.state.sprite);
    traced!(8575, draw_player(g));
    g.cycles += 76;
    fn advance_axis(pixel: &mut u8, tile: &mut u8, offset: &mut u8, delta: i8) -> u64 {
        *pixel = pixel.wrapping_add_signed(delta);
        let next = offset.wrapping_add_signed(delta);
        *offset = next & 7;
        let (new_tile, crossings) = shifted_tile(*tile, next);
        *tile = new_tile;
        2 + 4 * crossings
    }

    let player = &mut *g.state;
    g.cycles += advance_axis(
        &mut player.x,
        &mut player.tile_x,
        &mut player.offset_x,
        player.dx,
    );
    g.cycles += advance_axis(
        &mut player.y,
        &mut player.tile_y,
        &mut player.offset_y,
        player.dy,
    );
    let (pose, offset) = match g.state.facing.signum() {
        0 => (12, g.state.offset_y),
        1 => (6, g.state.offset_x),
        _ => (9, g.state.offset_x),
    };
    #[cfg(test)]
    {
        g.state.index = pose;
        g.state.value = 2;
    }
    let climbing = g.state.action() == Action::Climb;
    let moving = if climbing { g.state.dy } else { g.state.dx } != 0;
    g.cycles += timing::player_pose(g.state.facing, offset, climbing, moving);
    let frame = if moving {
        [0, 1, 0, 2][usize::from(offset / 2)]
    } else {
        0
    };
    snapshot!(g, a = pose + frame);
    g.state.sprite = pose + frame;
    traced!(8692, draw_player(g));
}

fn check_pickup(g: &mut Game) -> Phase {
    snapshot!(g, a = g.state.offset_y);
    let y = g.state.tile_y.wrapping_add(u8::from(g.state.offset_y >= 4));
    #[cfg(test)]
    {
        g.state.value = y;
    }
    let cell = probe(
        g,
        #[cfg(test)]
        8708,
        g.state.tile_x,
        y,
    );
    #[cfg(test)]
    {
        g.state.index = cell.0;
    }
    g.cycles += 31;
    let Some(kind) = cell.pickup() else {
        snapshot!(g, a = g.nz(0));
        g.cycles += 7;
        return g.transition(PlayFootstep, 0);
    };
    let grain = kind == Pickup::Grain;
    if !grain {
        g.state.eggs = g.state.eggs.wrapping_sub(1);
    }
    let pitch = if grain { 5 } else { 6 };
    #[cfg(test)]
    {
        g.state.pickup_note[4] = pitch;
    }
    g.request = Request::Sound(Note {
        channel: 16,
        envelope: 3,
        pitch,
        duration: 4,
    });
    snapshot!(g, x = 168, y = 12, a = g.nz(7));
    g.cycles += if grain { 23 } else { 27 };
    super::requests::await_host(
        g,
        SystemRequest,
        if grain { CollectGrain } else { CollectEgg },
        0,
    )
}

pub(super) fn collect(g: &mut Game, kind: Pickup) -> Phase {
    let y = g.state.tile_y.wrapping_add(u8::from(g.state.offset_y >= 4));
    let cell = g.state.tiles[usize::from(y) * 20 + usize::from(g.state.tile_x)];
    g.state.active_record_mut().collect(kind, cell.item_index());
    snapshot!(g, x = g.state.tile_x, y = g.state.value);
    g.cycles += 37;
    if kind == Pickup::Grain {
        traced!(8809, erase_pickup(g, kind, g.state.tile_x, y));
        snapshot!(g, a = 5, x = 6);
        traced!(8816, add_score(g, 6, 5));
        snapshot!(g, a = g.nz(20));
        g.state.freeze = 20;
        g.cycles += 21;
    } else {
        traced!(8754, erase_pickup(g, kind, g.state.tile_x, y));
        let points = g.state.level / 4 + 1;
        snapshot!(g, a = points.min(10), x = 5);
        traced!(8772, add_score(g, 5, points.min(10)));
        g.cycles += 32 + if points < 10 { 1 } else { 2 };
    }
    g.transition(PlayFootstep, 0)
}
