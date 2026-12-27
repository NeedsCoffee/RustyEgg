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
    #[cfg(not(test))]
    pub(super) lives: u8,
    #[cfg(not(test))]
    level: u8,
    pub(super) score: Score,
    pub(super) bonus: [u8; 3],
    #[cfg(not(test))]
    pub(super) bonus_done: bool,
    #[cfg(test)]
    pub(super) bonus_done: u8,
    #[cfg(test)]
    reserved: [u8; 4],
    #[cfg(test)]
    pickups: [[u8; 16]; 2],
    #[cfg(not(test))]
    pickups: [[bool; 16]; 2],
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
    #[cfg(test)]
    pub(super) lives: [u8; 4],
    #[cfg(test)]
    pub(super) levels: [u8; 4],
    pub(super) score: Score,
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
    #[cfg(test)]
    pub(super) extra_life: u8,
    #[cfg(not(test))]
    pub(super) extra_life: bool,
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
    #[cfg(test)]
    pub(super) lifts: u8,
    #[cfg(not(test))]
    pub(super) lifts: bool,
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
    pub(super) rng: GameRng,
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
    pub(super) rankings: [Ranking; 10],
    #[cfg(test)]
    pub(super) spare: [u8; 48],
    pub(super) records: [PlayerRecord; 4],
    pub(super) tiles: [Tile; 512],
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

    pub(super) fn has_lift(&self) -> bool {
        #[cfg(test)]
        {
            self.lifts != 0
        }
        #[cfg(not(test))]
        {
            self.lifts
        }
    }

    pub(super) fn request_life(&mut self) {
        #[cfg(test)]
        {
            self.extra_life = self.extra_life.wrapping_add(1);
        }
        #[cfg(not(test))]
        {
            self.extra_life = true;
        }
    }

    pub(super) fn take_extra_life(&mut self) -> bool {
        let pending = std::mem::take(&mut self.extra_life);
        #[cfg(test)]
        {
            pending != 0
        }
        #[cfg(not(test))]
        {
            pending
        }
    }

    pub(super) fn reset_players(&mut self) {
        #[cfg(test)]
        {
            self.lives.fill(5);
            self.levels.fill(0);
        }
        #[cfg(not(test))]
        for record in &mut self.records {
            record.lives = 5;
            record.level = 0;
        }
    }

    pub(super) fn lives(&self, player: u8) -> u8 {
        #[cfg(test)]
        {
            self.lives[usize::from(player)]
        }
        #[cfg(not(test))]
        {
            self.records[usize::from(player)].lives
        }
    }

    pub(super) fn active_lives_mut(&mut self) -> &mut u8 {
        #[cfg(test)]
        {
            &mut self.lives[usize::from(self.player)]
        }
        #[cfg(not(test))]
        {
            &mut self.active_record_mut().lives
        }
    }

    pub(super) fn load_turn(&mut self) {
        #[cfg(test)]
        {
            self.level = self.levels[usize::from(self.player)];
        }
        #[cfg(not(test))]
        {
            self.level = self.active_record().level;
        }
        let PlayerRecord {
            score,
            bonus,
            bonus_done,
            ..
        } = *self.active_record();
        (self.score, self.bonus, self.bonus_done) = (score, bonus, bonus_done);
    }

    pub(super) fn save_turn(&mut self) {
        #[cfg(test)]
        {
            self.levels[usize::from(self.player)] = self.level;
        }
        #[cfg(not(test))]
        {
            self.active_record_mut().level = self.level;
        }
        let record = &mut self.records[usize::from(self.player)];
        record.score = self.score;
        record.bonus = self.bonus;
        record.bonus_done = self.bonus_done;
    }

    pub(super) fn active_record(&self) -> &PlayerRecord {
        &self.records[usize::from(self.player)]
    }

    pub(super) fn active_record_mut(&mut self) -> &mut PlayerRecord {
        &mut self.records[usize::from(self.player)]
    }

    pub(super) fn record_death(&mut self) {
        self.dead = self.dead.wrapping_add(1);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pickup {
    Egg,
    Grain,
}

impl Pickup {
    pub(super) fn sprite(self) -> u8 {
        match self {
            Self::Egg => 3,
            Self::Grain => 4,
        }
    }
    pub(super) fn colour(self) -> u8 {
        match self {
            Self::Egg => 2,
            Self::Grain => 8,
        }
    }
}

impl PlayerRecord {
    pub(super) fn reset_pickups(&mut self) {
        self.pickups = Default::default();
    }
    pub(super) fn collected(&self, kind: Pickup, index: u8) -> bool {
        let flag = self.pickups[kind as usize][usize::from(index)];
        #[cfg(test)]
        {
            flag != 0
        }
        #[cfg(not(test))]
        {
            flag
        }
    }
    pub(super) fn collect(&mut self, kind: Pickup, index: u8) {
        let flag = &mut self.pickups[kind as usize][usize::from(index)];
        #[cfg(test)]
        {
            *flag = flag.wrapping_sub(1);
        }
        #[cfg(not(test))]
        {
            *flag = true;
        }
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Tile(pub(super) u8);

impl Tile {
    pub(super) const EMPTY: Self = Self(0);
    pub(super) const PLATFORM: Self = Self(1);
    pub(super) fn with_ladder(self) -> Self {
        Self(2 | u8::from(self != Self::EMPTY))
    }
    pub(super) fn platform(self) -> bool {
        self.0 & 1 != 0
    }
    pub(super) fn ladder(self) -> bool {
        self.0 & 2 != 0
    }
    pub(super) fn item(kind: Pickup, index: u8) -> Self {
        Self(
            (index << 4)
                | match kind {
                    Pickup::Egg => 4,
                    Pickup::Grain => 8,
                },
        )
    }
    pub(super) fn pickup(self) -> Option<Pickup> {
        match self.0 & 12 {
            0 => None,
            4 => Some(Pickup::Egg),
            _ => Some(Pickup::Grain),
        }
    }
    pub(super) fn item_index(self) -> u8 {
        self.0 >> 4
    }
}

#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct GameRng(#[cfg(test)] [u8; 4], #[cfg(not(test))] u32);

impl GameRng {
    pub(super) fn reset(&mut self) {
        self.set(0x7676_7676);
    }
    fn set(&mut self, seed: u32) {
        #[cfg(test)]
        {
            self.0 = seed.to_be_bytes();
        }
        #[cfg(not(test))]
        {
            self.0 = seed;
        }
    }
    pub(super) fn seed(self) -> u32 {
        #[cfg(test)]
        {
            u32::from_be_bytes(self.0)
        }
        #[cfg(not(test))]
        {
            self.0
        }
    }
    pub(super) fn byte(self) -> u8 {
        (self.seed() >> 24) as u8
    }
    pub(super) fn advance(&mut self) -> u8 {
        // The two feedback taps are bits 6 and 3 of the leading byte.
        let seed = self.seed();
        let feedback = ((seed >> 30) ^ (seed >> 27)) & 1;
        self.set((seed << 1) | feedback);
        self.byte()
    }
}

// The on-disk ranking format stores eight decimal digits followed by eight name bytes.
#[repr(transparent)]
#[derive(Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Score {
    pub(super) digits: [u8; 8],
}

impl Score {
    pub(super) fn add_digit(&mut self, place: usize, points: u8) -> (u8, u8, bool) {
        let old = self.digits[place];
        let sum = old.wrapping_add(points);
        let carry = sum >= 10;
        let digit = if carry { sum - 10 } else { sum };
        self.digits[place] = digit;
        (old, digit, carry)
    }
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Zeroable, bytemuck::Pod, PartialEq, Eq)]
pub(super) struct Ranking {
    pub(super) score: Score,
    pub(super) name: [u8; 8],
}
