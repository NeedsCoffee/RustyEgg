use super::Direction;
use super::Game;
use super::Hen;
use super::drawing::draw_tile;
use super::pixel_position;
use super::players::random_byte;
use super::scores::draw_digit;
use super::select_sprite;
use super::sprite::xor_sprite;
use super::timing;
use super::{Pickup, Tile};

// A descending player can contact the platform one row above
// the foot probe. The two sides have different edge and subpixel limits.
pub(super) fn check_platform(g: &mut Game) -> bool {
    let dx = g.state.dx;
    let left = dx < 0;
    if dx == 0 {
        snapshot!(g, a = g.nz(0), c = false);
        g.cycles += 15;
        return false;
    }
    g.cycles += if left { 6 } else { 8 };
    let at_edge = if left {
        g.state.x == 0
    } else {
        g.state.x >= 152
    };
    if at_edge {
        snapshot!(g, a = g.state.x, c = true);
        #[cfg(test)]
        g.nz(g.state.x.wrapping_sub(if left { 1 } else { 152 }));
        g.cycles += 16;
        return true;
    }
    let clear = if left {
        g.state.offset_x >= 2
    } else {
        g.state.offset_x < 5
    };
    if clear {
        snapshot!(g, a = g.state.offset_x, c = false);
        #[cfg(test)]
        g.nz(g.state.offset_x.wrapping_sub(if left { 2 } else { 5 }));
        g.cycles += 23;
        return false;
    }
    if g.state.dy == 2 {
        snapshot!(g, a = 2, c = false);
        #[cfg(test)]
        g.nz(0);
        g.cycles += 30;
        return false;
    }
    g.cycles += 21;
    let x = g
        .state
        .tile_x
        .wrapping_add_signed(if left { -1 } else { 1 });
    let height = g.state.offset_y.wrapping_add_signed(g.state.dy);
    let mut y = g.state.tile_y;
    g.cycles += 20;
    if height < 8 {
        g.cycles += 1;
    } else if height < 136 {
        y = y.wrapping_add(1);
        g.cycles += 5;
    } else {
        y = y.wrapping_sub(1);
        g.cycles += 7;
    }
    snapshot!(g, a = height, x = x, y = y);
    let tile = probe(
        g,
        #[cfg(test)]
        if left { 8871 } else { 8934 },
        x,
        y,
    );
    g.cycles += 18;
    #[cfg(test)]
    {
        g.nz(g.a.wrapping_sub(1));
        g.c = g.a == 1;
    }
    if tile == Tile::PLATFORM {
        g.cycles += 1;
        return true;
    }
    snapshot!(g, a = g.nz(g.state.dy as u8));
    g.cycles += 5;
    if g.state.dy >= 0 {
        g.cycles += 1;
        return false;
    }
    snapshot!(g, x = x, y = y.wrapping_add(1));
    let tile = probe(
        g,
        #[cfg(test)]
        if left { 8886 } else { 8949 },
        x,
        y.wrapping_add(1),
    );
    #[cfg(test)]
    {
        g.nz(g.a.wrapping_sub(1));
        g.c = g.a == 1;
    }
    g.cycles += 17
        + if tile == Tile::PLATFORM {
            1
        } else if left {
            3
        } else {
            0
        };
    tile == Tile::PLATFORM
}

pub(super) fn erase_pickup(g: &mut Game, kind: Pickup, x: u8, y: u8) {
    #[cfg(test)]
    let address = if kind == Pickup::Grain { 8983 } else { 8964 };

    #[cfg(test)]
    {
        g.push(x);
        g.a = 0;
    }
    traced!(address, store_tile(g, x, y, Tile::EMPTY));
    g.state.colour = kind.colour();
    #[cfg(test)]
    {
        g.pop();
        g.x = x;
        g.a = kind.sprite();
    }
    traced!(address + 11, draw_tile(g, x, y, kind.sprite()));
    g.cycles += 38;
}
pub(super) fn draw_player(g: &mut Game) {
    g.cycles += 35;
    draw_character(
        g,
        g.state.sprite,
        g.state.x,
        g.state.y,
        #[cfg(test)]
        9002,
    );
}
pub(super) fn draw_bird(g: &mut Game) {
    g.cycles += 39;
    snapshot!(g, a = g.a.wrapping_add(15));
    draw_character(
        g,
        g.state.duck_pose.wrapping_add(15),
        g.state.duck_x,
        g.state.duck_y,
        #[cfg(test)]
        9023,
    );
}
fn draw_character(g: &mut Game, sprite: u8, x: u8, y: u8, #[cfg(test)] call: u16) {
    g.state.colour = 32;
    let image = traced!(call, select_sprite(g, sprite));
    snapshot!(g, x = x, y = y);
    let position = traced!(call + 7, pixel_position(g, x, y));
    traced!(call + 10, xor_sprite(g, position, image));
}

// The pecking frame extends eight pixels to the left.
pub(super) fn draw_hen(g: &mut Game, index: usize) {
    let hen = g.state.hen(index);
    let frame = hen.pose.wrapping_add(21);
    g.state.colour = 128;
    #[cfg(test)]
    {
        g.a = frame;
        g.push(frame);
    }
    let image = traced!(9050, select_sprite(g, frame));
    #[cfg(test)]
    g.pop();
    let peck = frame >= 29;
    let x = if peck { hen.x.wrapping_sub(8) } else { hen.x };
    snapshot!(g, x = x, y = hen.y);
    let position = traced!(9071, pixel_position(g, x, hen.y));
    traced!(9074, xor_sprite(g, position, image));
    g.cycles += 64 + if peck { 6 } else { 1 };
}

pub(super) fn animate_lift(g: &mut Game) {
    snapshot!(g, a = g.nz(g.state.lifts));
    g.cycles += 11;
    if !g.state.has_lift() {
        g.cycles += 1;
        return;
    }
    let slot = g.state.moving_lift();
    let second = slot == 1;
    let y = g.state.lift_y[slot].wrapping_add(2);
    let next = if y == 224 { 6 } else { y };
    g.state.colour = 2;
    #[cfg(test)]
    let mut calls = [9098, 9127].into_iter();
    for height in [g.state.lift_y[slot], next] {
        #[cfg(test)]
        let call = calls.next().unwrap();
        #[cfg(test)]
        {
            g.state.value = height;
        }
        snapshot!(g, a = 5);
        let image = traced!(call, select_sprite(g, 5));
        snapshot!(g, x = g.state.lift_x, y = height);
        let position = traced!(call + 7, pixel_position(g, g.state.lift_x, height));
        traced!(call + 10, xor_sprite(g, position, image));
    }
    g.state.lift_y[slot] = next;
    snapshot!(g, a = g.nz(!g.state.second_lift));
    g.state.second_lift = !g.state.second_lift;
    g.cycles += 98 + if second { 12 } else { 8 } + if y == 224 { 5 } else { 1 };
}

fn read_tile(g: &mut Game, x: u8, y: u8) -> Tile {
    if y >= 25 || x >= 20 {
        g.cycles += if y >= 25 { 13 } else { 17 };
        snapshot!(g, c = true, a = g.nz(0));
        return Tile::EMPTY;
    }
    let index = traced!(9170, tile_index(g, x, y));
    g.cycles += 26 + u64::from(index >= 256);
    let tile = g.state.tiles[index];
    snapshot!(g, a = g.nz(tile.0));
    tile
}
pub(super) fn store_tile(g: &mut Game, x: u8, y: u8, tile: Tile) {
    let index = traced!(9186, tile_index(g, x, y));
    g.cycles += 19 + u64::from(index >= 256);
    g.state.tiles[index] = tile;
}
pub(super) fn tile_index(g: &mut Game, x: u8, y: u8) -> usize {
    let offset = 20 * usize::from(y);
    let column = usize::from(x);
    let crossed = offset % 256 + column >= 256;
    g.cycles += 50 + u64::from(crossed);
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
        if y >= 25 {
            g.cycles = g.cycles - u64::from(crossed) + u64::from(overflow);
        }
    }
    offset + column
}
// Every eighth update moves the duck. The halfway slot advances the
// countdown, and the remaining slots rotate through the hens.
pub(super) fn update_birds(g: &mut Game) {
    g.state.update_slot = g.state.update_slot.wrapping_add(1);
    match g.state.update_slot {
        8 => {
            g.cycles += 20;
            g.state.update_slot = 0;
            move_duck(g);
        }
        4 => {
            g.cycles += 20;
            snapshot!(g, c = true);
            advance_clock(g);
        }
        _ => {
            g.cycles += 21;
            snapshot!(g, a = g.state.update_slot);
            let next = g.state.hen_index.checked_sub(1);
            let index = next.unwrap_or(g.state.last_hen);
            g.state.hen_index = index;
            snapshot!(g, x = index);
            g.cycles += if next.is_none() { 21 } else { 16 };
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

fn move_duck(g: &mut Game) {
    let mut facing = g.state.duck_pose & 2;
    g.cycles += 13;
    if !g.state.duck_released() {
        g.cycles += 1;
    } else {
        let right = g.state.duck_x.wrapping_add(4) < g.state.x;
        let up = g.state.y.wrapping_add(4) >= g.state.duck_y;
        facing = if right { 0 } else { 2 };
        g.cycles += if right { 32 } else { 30 };
        g.cycles += if up { 27 } else { 25 };
        for (axis, positive) in [(&mut g.state.duck_dx, right), (&mut g.state.duck_dy, up)] {
            let speed = *axis;
            let proposed = speed.wrapping_add(if positive { 1 } else { -1 });
            if (-5..=5).contains(&proposed) {
                *axis = proposed;
                g.cycles += 1;
            } else {
                g.cycles += 5;
            }
        }
        for (bounce, axis) in [
            (
                g.state.duck_y.wrapping_add_signed(g.state.duck_dy) < 40,
                &mut g.state.duck_dy,
            ),
            (
                g.state.duck_x.wrapping_add_signed(g.state.duck_dx) >= 144,
                &mut g.state.duck_dx,
            ),
        ] {
            if bounce {
                *axis = axis.wrapping_neg();
                g.cycles += 25;
            } else {
                g.cycles += 13;
            }
        }
    }
    #[cfg(test)]
    {
        g.state.work[0] = facing;
    }
    snapshot!(g, a = g.state.duck_pose);
    traced!(9368, draw_bird(g));
    g.state.duck_x = g.state.duck_x.wrapping_add_signed(g.state.duck_dx);
    g.state.duck_y = g.state.duck_y.wrapping_add_signed(g.state.duck_dy);
    g.state.duck_pose = facing | ((g.state.duck_pose & 1) ^ 1);
    snapshot!(g, a = g.state.duck_pose);
    traced!(9395, draw_bird(g));
    g.cycles += 56;
}

pub(super) fn probe(g: &mut Game, #[cfg(test)] call: u16, x: u8, y: u8) -> Tile {
    snapshot!(g, x = x, y = y);
    traced!(call, read_tile(g, x, y))
}

#[derive(Clone, Copy, Default)]
struct Directions(u8);

impl Directions {
    fn insert(&mut self, direction: Direction) {
        self.0 |= direction as u8;
    }
    fn remove(&mut self, direction: Direction) {
        self.0 &= !(direction as u8);
    }
    fn sample(self, byte: u8) -> Self {
        Self(self.0 & byte)
    }
}

fn unique_direction(g: &mut Game, #[cfg(test)] _call: u16, mask: Directions) -> bool {
    #[cfg(test)]
    {
        g.call(_call);
        g.sp = g.sp.wrapping_add(2);
    }
    g.cycles += timing::direction_scan(mask.0);
    snapshot!(g, c = true);
    mask.0.is_power_of_two()
}

fn select_direction(g: &mut Game, mut options: Directions, current: Direction) -> Direction {
    if unique_direction(
        g,
        #[cfg(test)]
        9516,
        options,
    ) {
        g.cycles += 14;
        return Direction::from_bit(options.0);
    }
    // At a junction the hen may turn, but cannot double back.
    options.remove(current.opposite());
    g.cycles += if current.horizontal() { 33 } else { 31 };
    if unique_direction(
        g,
        #[cfg(test)]
        9553,
        options,
    ) {
        g.cycles += 14;
        return Direction::from_bit(options.0);
    }
    #[cfg(test)]
    {
        g.state.work[3] = options.0;
    }
    g.cycles += 7;
    // Rejected draws still advance the shared random sequence.
    loop {
        let choice = options.sample(traced!(9574, random_byte(g)));
        g.cycles += 25;
        if unique_direction(
            g,
            #[cfg(test)]
            9583,
            choice,
        ) {
            g.cycles += 11;
            return Direction::from_bit(choice.0);
        }
        g.cycles += 1;
    }
}

fn choose_direction(g: &mut Game, i: usize) {
    let hen = g.state.hen(i);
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
        let tile = probe(
            g,
            #[cfg(test)]
            match direction as u8 {
                1 => 9451,
                2 => 9466,
                8 => 9484,
                _ => 9503,
            },
            x.wrapping_add_signed(dx),
            y.wrapping_add_signed(dy),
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
    g.state.set_hen(i, Hen { direction, ..hen });
    g.cycles += 11;
    if !direction.horizontal() {
        g.cycles += 1;
        return;
    }
    let left = direction == Direction::Left;
    g.cycles += if left { 21 } else { 19 };
    let tile = if left {
        probe(
            g,
            #[cfg(test)]
            9615,
            x.wrapping_sub(1),
            y,
        )
    } else {
        probe(
            g,
            #[cfg(test)]
            9626,
            x.wrapping_add(1),
            y,
        )
    };
    if tile.pickup() == Some(Pickup::Grain) {
        g.state.set_hen(
            i,
            Hen {
                step: 2,
                ..g.state.hen(i)
            },
        );
        g.cycles += 17;
    } else {
        g.cycles += 5;
    }
}

fn move_hen(g: &mut Game, i: usize) {
    let phase = g.state.hen(i).step;
    g.cycles += 11;
    match phase {
        0 => {
            g.cycles += 4;
            choose_direction(g, i);
        }
        1 => g.cycles += 3,
        4 => {
            g.cycles += 53;
            let left = g.state.hen(i).direction == Direction::Left;
            let x = g
                .state
                .hen(i)
                .col
                .wrapping_add_signed(if left { -1 } else { 1 });
            let y = g.state.hen(i).row;
            #[cfg(test)]
            {
                g.state.work[0] = g.state.hen(i).col;
                g.state.work[1] = y;
            }
            #[cfg(test)]
            {
                g.state.work[2] = x;
            }
            g.cycles += if left { 1 } else { 4 };
            let cell = probe(
                g,
                #[cfg(test)]
                9684,
                x,
                y,
            );
            #[cfg(test)]
            {
                g.state.value = cell.0;
            }
            if cell.pickup() == Some(Pickup::Grain) {
                g.state
                    .active_record_mut()
                    .collect(Pickup::Grain, cell.item_index());
                snapshot!(g, x = x, y = y);
                traced!(9710, erase_pickup(g, Pickup::Grain, x, y));
                g.cycles += 37;
            } else {
                g.cycles += 1;
            }
        }
        _ => g.cycles += 11,
    }
    traced!(9713, draw_hen(g, i));
    let mut hen = g.state.hen(i);
    let direction = hen.direction;
    let phase = hen.step;
    g.cycles += 23;
    if phase < 2 {
        let (pixel, tile, step, pose) = match direction {
            Direction::Left => (&mut hen.x, &mut hen.col, -1, 2),
            Direction::Right => (&mut hen.x, &mut hen.col, 1, 0),
            Direction::Up => (&mut hen.y, &mut hen.row, 1, 4),
            Direction::Down | Direction::Idle => (&mut hen.y, &mut hen.row, -1, 4),
        };
        *pixel = pixel.wrapping_add_signed(step * 4);
        if phase != 0 {
            *tile = tile.wrapping_add_signed(step);
        }
        hen.step = phase ^ 1;
        hen.pose = pose + (phase ^ 1);
        g.cycles += timing::hen_step(direction, phase != 0);
        g.state.set_hen(i, hen);
        traced!(9843, draw_hen(g, i));
    } else {
        let next = (phase << 1) & 31;
        hen.step = next;
        hen.pose = 6 * u8::from(next != 0)
            + 2 * u8::from(direction == Direction::Left)
            + u8::from(next == 8);
        g.cycles += timing::hen_peck(direction, next);
        g.state.set_hen(i, hen);
        traced!(9883, draw_hen(g, i));
    }
}
// Draw each old digit, propagate the decimal borrow, then draw its replacement.
fn countdown(g: &mut Game, bonus: bool) -> bool {
    let x = if bonus { 102 } else { 145 };
    #[cfg(test)]
    let (_call, draw) = if bonus { (9954, 10022) } else { (9902, 10003) };
    g.cycles += 5;
    for i in (0..3).rev() {
        #[cfg(test)]
        {
            g.state.index = i as u8;
        }
        let old = if bonus {
            g.state.bonus[i]
        } else {
            g.state.timer[i]
        };
        let (value, borrow) = old.overflowing_sub(1);
        let new = if borrow { 9 } else { value };
        for (pass, digit) in [old, new].into_iter().enumerate() {
            #[cfg(test)]
            g.call(_call + pass as u16 * 14);
            snapshot!(g, a = digit, x = x + 5 * i as u8, y = 231);
            traced!(draw, draw_digit(g, x + 5 * i as u8, 231, digit));
            #[cfg(test)]
            {
                g.sp = g.sp.wrapping_add(2);
            }
            if pass == 0 {
                #[cfg(test)]
                g.push(u8::from(g.c) | (u8::from(value == 0) << 1) | (value & 128));
                let digits = if bonus {
                    &mut g.state.bonus
                } else {
                    &mut g.state.timer
                };
                digits[i] = new;
            }
        }
        #[cfg(test)]
        g.pop();
        #[cfg(test)]
        {
            g.state.index = (i as u8).wrapping_sub(1);
        }
        g.cycles += 105;
        if !borrow {
            g.cycles += 1;
            break;
        }
        g.cycles += 7;
    }
    let digits = if bonus { g.state.bonus } else { g.state.timer };
    snapshot!(g, a = g.nz(digits.iter().sum()), c = false);
    g.cycles += 13;
    digits == [0; 3]
}

fn advance_clock(g: &mut Game) {
    g.state.colour = 8;
    snapshot!(g, a = g.state.freeze);
    g.cycles += 10;
    if g.state.freeze != 0 {
        g.state.freeze -= 1;
        #[cfg(test)]
        g.nz(g.state.freeze);
        g.cycles += 11;
        return;
    }
    g.cycles += 1;
    if countdown(g, false) {
        g.state.record_death();
        #[cfg(test)]
        g.nz(g.state.dead);
        g.cycles += 11;
        return;
    }
    g.cycles += 6;
    snapshot!(g, a = g.nz(g.state.timer[2]));
    if g.state.timer[2] != 0 {
        #[cfg(test)]
        {
            g.c = g.a >= 5;
            g.nz(g.a.wrapping_sub(5));
        }
        g.cycles += 4;
        if g.state.timer[2] != 5 {
            g.cycles += 6;
            return;
        }
    }
    g.cycles += 6;
    snapshot!(g, a = g.nz(g.state.bonus_done));
    if !g.state.bonus_finished() {
        g.cycles += 1;
        decrement_bonus(g);
    } else {
        g.cycles += 6;
    }
}
pub(super) fn decrement_bonus(g: &mut Game) {
    if countdown(g, true) {
        #[cfg(test)]
        {
            g.state.bonus_done = g.state.bonus_done.wrapping_add(1);
        }
        #[cfg(not(test))]
        {
            g.state.bonus_done = true;
        }
        #[cfg(test)]
        g.nz(g.state.bonus_done);
        g.cycles += 5;
    } else {
        g.cycles += 2;
    }
    g.cycles += 6;
}
pub(super) fn collisions(g: &mut Game) {
    let hens = g.state.hen_count;
    g.cycles += if hens == 0 { 6 } else { 10 };
    for index in 0..hens {
        snapshot!(g, x = index);
        let hen = g.state.hen(usize::from(index));
        let dx = hen.x.wrapping_sub(g.state.x) as i8;
        g.cycles += 33 + u64::from(index + 1 < hens);
        if (-5..=5).contains(&dx) {
            let dy = super::probe_height(hen.y, 1).wrapping_sub(g.state.y) as i8;
            g.cycles += 19;
            if (-14..=14).contains(&dy) {
                g.state.record_death();
                g.cycles += 5;
            } else {
                g.cycles += 1;
            }
        } else {
            g.cycles += 1;
        }
    }
    if hens != 0 {
        #[cfg(test)]
        {
            g.state.counter = hens;
        }
        snapshot!(g, c = true);
    }
    snapshot!(g, a = g.nz(g.state.duck_free));
    g.cycles += 11;
    if !g.state.duck_released() {
        g.cycles += 1;
        return;
    }
    let dx = g.state.duck_x.wrapping_sub(g.state.x) as i8;
    let dy = super::probe_height(g.state.duck_y, 5).wrapping_sub(g.state.y) as i8;
    // The duck's hitbox extends farther to the left of the player.
    for (distance, bounds, cost) in [(dx, -9..=1, 20), (dy, -14..=14, 18)] {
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
