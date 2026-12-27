//! Live gameplay state. Only the differential tests need the original byte layout.
use bytemuck::Zeroable;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum Action {
    Walk,
    Climb,
    Jump,
    Fall,
    Ride,
}

// Direction bits are also used to sample a legal move from the random byte.
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum Direction {
    #[default]
    Idle = 0,
    Left = 1,
    Right = 2,
    Up = 4,
    Down = 8,
}

impl Direction {
    pub(super) fn from_bit(bit: u8) -> Self {
        match bit {
            0 => Self::Idle,
            1 => Self::Left,
            2 => Self::Right,
            4 => Self::Up,
            8 => Self::Down,
            _ => unreachable!("expected one direction bit"),
        }
    }

    pub(super) fn horizontal(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }

    pub(super) fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Idle => Self::Idle,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
pub(super) struct Hen {
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) col: u8,
    pub(super) row: u8,
    pub(super) step: u8,
    pub(super) pose: u8,
    pub(super) direction: Direction,
}

#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct PlayerRecord {
    pub(super) score: [u8; 8],
    pub(super) bonus: [u8; 3],
    #[cfg(not(test))]
    pub(super) bonus_done: bool,
    #[cfg(test)]
    pub(super) bonus_done: u8,
    #[cfg(test)]
    reserved: [u8; 4],
    pub(super) pickups: [u8; 32],
    #[cfg(test)]
    spare: [u8; 16],
}

#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct GameState {
    #[cfg(test)]
    pub(super) clock: [u8; 2],
    #[cfg(test)]
    system: [u8; 25],
    #[cfg(test)]
    pub(super) menu_depth: u8,
    pub(super) freeze: u8,
    pub(super) timer: [u8; 3],
    pub(super) lives: [u8; 4],
    pub(super) levels: [u8; 4],
    pub(super) score: [u8; 8],
    pub(super) duck_x: u8,
    pub(super) duck_y: u8,
    pub(super) duck_dx: i8,
    pub(super) duck_dy: i8,
    pub(super) duck_pose: u8,
    #[cfg(not(test))]
    pub(super) duck_free: bool,
    #[cfg(test)]
    pub(super) duck_free: u8,
    pub(super) hen_index: u8,
    pub(super) last_hen: u8,
    pub(super) update_slot: u8,
    pub(super) eggs: u8,
    pub(super) bonus: [u8; 3],
    #[cfg(not(test))]
    pub(super) bonus_done: bool,
    #[cfg(test)]
    pub(super) bonus_done: u8,
    pub(super) extra_life: u8,
    pub(super) score_x: u8,
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) tile_x: u8,
    pub(super) tile_y: u8,
    pub(super) offset_x: u8,
    pub(super) offset_y: u8,
    pub(super) dx: i8,
    pub(super) dy: i8,
    pub(super) sprite: u8,
    #[cfg(not(test))]
    action: Action,
    #[cfg(test)]
    pub(super) action: u8,
    pub(super) age: u8,
    pub(super) drift: i8,
    pub(super) facing: i8,
    pub(super) difficulty: u8,
    #[cfg(test)]
    pub(super) record: u8,
    pub(super) dead: u8,
    pub(super) level: u8,
    #[cfg(test)]
    pub(super) level_ptr: [u8; 2],
    #[cfg(test)]
    pub(super) platforms: u8,
    #[cfg(test)]
    pub(super) ladders: u8,
    pub(super) lifts: u8,
    #[cfg(test)]
    pub(super) grain_count: u8,
    pub(super) hen_count: u8,
    pub(super) lift_x: u8,
    pub(super) lift_y: [u8; 2],
    #[cfg(not(test))]
    pub(super) second_lift: bool,
    #[cfg(test)]
    pub(super) second_lift: u8,
    pub(super) layout: u8,
    pub(super) player: u8,
    pub(super) player_count: u8,
    pub(super) active_players: u8,
    pub(super) input: u8,
    pub(super) bindings: [u8; 5],
    pub(super) seed: [u8; 4],
    #[cfg(test)]
    pub(super) reserved: [u8; 6],
    #[cfg(test)]
    pub(super) screen_ptr: [u8; 2],
    #[cfg(test)]
    pub(super) scanline: u8,
    #[cfg(test)]
    pub(super) half_pixel: u8,
    #[cfg(test)]
    pub(super) text_column: u8,
    #[cfg(test)]
    pub(super) text_length: u8,
    #[cfg(test)]
    pub(super) source: [u8; 2],
    #[cfg(test)]
    pub(super) height: u8,
    #[cfg(test)]
    pub(super) width: u8,
    #[cfg(test)]
    pub(super) stride: u8,
    #[cfg(test)]
    pub(super) padding: [u8; 4],
    pub(super) colour: u8,
    #[cfg(test)]
    pub(super) input_mask: u8,
    #[cfg(test)]
    pub(super) pixel_count: u8,
    #[cfg(test)]
    pub(super) pixel_mask: u8,
    #[cfg(test)]
    pub(super) scratch: [u8; 5],
    #[cfg(test)]
    pub(super) index: u8,
    #[cfg(test)]
    pub(super) value: u8,
    #[cfg(test)]
    pub(super) counter: u8,
    #[cfg(test)]
    pub(super) work: [u8; 4],
    #[cfg(test)]
    pub(super) workspace: [u8; 881],
    #[cfg(not(test))]
    hens: [Hen; 5],
    #[cfg(test)]
    hen_bytes: [[u8; 5]; 7],
    #[cfg(test)]
    pub(super) gap: [u8; 13],
    pub(super) rankings: [u8; 160],
    #[cfg(test)]
    pub(super) spare: [u8; 48],
    pub(super) records: [PlayerRecord; 4],
    pub(super) tiles: [u8; 512],
    // Three eight-byte MOS sound blocks are mutable game assets.
    #[cfg(test)]
    level_text: [u8; 1176],
    #[cfg(test)]
    pub(super) movement_note: [u8; 8],
    #[cfg(test)]
    pub(super) death_note: [u8; 8],
    #[cfg(test)]
    pub(super) pickup_note: [u8; 8],
    #[cfg(test)]
    graphics: [u8; 7340],
    pub(super) score_line: [u8; 2],
    #[cfg(test)]
    score_commands: [u8; 8],
    pub(super) name_line: [u8; 2],
    #[cfg(test)]
    name_commands: [u8; 58],
    pub(super) entered_name: [u8; 9],
    #[cfg(test)]
    menu_commands: [u8; 461],
    pub(super) palette: [u8; 2],
    #[cfg(test)]
    trailing: [u8; 1158],
    pub(super) screen: [u8; 20480],
    pub(super) keyboard: [u8; 128],
    #[cfg(test)]
    pub(super) unused: [u8; 32640],
}

#[cfg(test)]
impl std::ops::Deref for GameState {
    type Target = [u8; 65536];
    fn deref(&self) -> &Self::Target {
        bytemuck::cast_ref(self)
    }
}
#[cfg(test)]
impl std::ops::DerefMut for GameState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        bytemuck::cast_mut(self)
    }
}

impl GameState {
    pub(super) fn duck_released(&self) -> bool {
        #[cfg(test)]
        {
            self.duck_free != 0
        }
        #[cfg(not(test))]
        {
            self.duck_free
        }
    }

    pub(super) fn bonus_finished(&self) -> bool {
        #[cfg(test)]
        {
            self.bonus_done != 0
        }
        #[cfg(not(test))]
        {
            self.bonus_done
        }
    }

    pub(super) fn moving_lift(&self) -> usize {
        #[cfg(test)]
        {
            usize::from(self.second_lift != 0)
        }
        #[cfg(not(test))]
        {
            usize::from(self.second_lift)
        }
    }

    pub(super) fn action(&self) -> Action {
        #[cfg(not(test))]
        {
            self.action
        }
        #[cfg(test)]
        match self.action {
            0 => Action::Walk,
            1 => Action::Climb,
            2 => Action::Jump,
            3 => Action::Fall,
            _ => Action::Ride,
        }
    }

    pub(super) fn set_action(&mut self, action: Action) {
        #[cfg(not(test))]
        {
            self.action = action;
        }
        #[cfg(test)]
        {
            self.action = action as u8;
        }
    }

    // The oracle stores one row per attribute rather than one record per hen.
    pub(super) fn hen(&self, index: usize) -> Hen {
        #[cfg(not(test))]
        {
            self.hens[index]
        }
        #[cfg(test)]
        {
            Hen {
                x: self.hen_bytes[0][index],
                y: self.hen_bytes[1][index],
                col: self.hen_bytes[2][index],
                row: self.hen_bytes[3][index],
                step: self.hen_bytes[4][index],
                pose: self.hen_bytes[5][index],
                direction: Direction::from_bit(self.hen_bytes[6][index]),
            }
        }
    }

    pub(super) fn set_hen(&mut self, index: usize, hen: Hen) {
        #[cfg(not(test))]
        {
            self.hens[index] = hen;
        }
        #[cfg(test)]
        {
            self.hen_bytes[0][index] = hen.x;
            self.hen_bytes[1][index] = hen.y;
            self.hen_bytes[2][index] = hen.col;
            self.hen_bytes[3][index] = hen.row;
            self.hen_bytes[4][index] = hen.step;
            self.hen_bytes[5][index] = hen.pose;
            self.hen_bytes[6][index] = hen.direction as u8;
        }
    }

    pub(super) fn pickup(&self, grain: bool, index: u8) -> u8 {
        self.records[usize::from(self.player)].pickups[16 * usize::from(grain) + usize::from(index)]
    }

    pub(super) fn mark_collected(&mut self, grain: bool, index: u8) {
        let slot = &mut self.records[usize::from(self.player)].pickups
            [16 * usize::from(grain) + usize::from(index)];
        *slot = slot.wrapping_sub(1);
    }
}
