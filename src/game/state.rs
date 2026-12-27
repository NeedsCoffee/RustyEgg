//! Live gameplay state. Only the differential tests need the original byte layout.
use super::actors::{Duck, Lift};
#[cfg(test)]
use super::hen::{Direction, HenPhase};
use super::{
    Ranking, Score,
    board::Board,
    hen::Hen,
    input::Controls,
    player::{PlayerPose, PlayerRecord},
    rng::GameRng,
    schedule::Schedule,
};
use bytemuck::Zeroable;
#[cfg(not(test))]
#[repr(u8)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
enum LifeState {
    #[default]
    Alive,
    Dead,
}

type PlayerRecords = [PlayerRecord; GameState::PLAYER_SLOTS as usize];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum Action {
    Walk,
    Climb,
    Jump,
    Fall,
    Ride,
}

#[derive(Clone, Copy, PartialEq, Eq, Zeroable)]
#[repr(i8)]
pub(super) enum Facing {
    Left = -1,
    Front = 0,
    Right = 1,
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
    pub(super) duck: Duck,
    pub(super) schedule: Schedule,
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
    #[cfg(test)]
    pub(super) score_x: u8,
    pub(super) motion: PlayerMotion,
    pub(super) difficulty: u8,
    #[cfg(test)]
    pub(super) record: u8,
    #[cfg(test)]
    pub(super) dead: u8,
    #[cfg(not(test))]
    life: LifeState,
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
    pub(super) lift: Lift,
    pub(super) layout: u8,
    pub(super) player: u8,
    pub(super) player_count: u8,
    pub(super) active_players: u8,
    pub(super) input: Controls,
    pub(super) bindings: super::input::Bindings,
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
    pub(super) colour: SpriteColour,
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
    pub(super) records: PlayerRecords,
    pub(super) board: Board,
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
    #[cfg(test)]
    pub(super) score_line: [u8; 2],
    #[cfg(test)]
    score_commands: [u8; 8],
    #[cfg(test)]
    pub(super) name_line: [u8; 2],
    #[cfg(test)]
    name_commands: [u8; 58],
    #[cfg(test)]
    pub(super) entered_name: [u8; 9],
    #[cfg(test)]
    menu_commands: [u8; 461],
    #[cfg(test)]
    pub(super) palette: [u8; 2],
    #[cfg(test)]
    trailing: [u8; 1158],
    pub(super) screen: [u8; super::mode2::SCREEN_BYTES],
    #[cfg(test)]
    pub(super) keyboard: [u8; 128],
    #[cfg(test)]
    pub(super) unused: [u8; 32640],
}

#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct PlayerMotion {
    pub(super) x: u8,
    pub(super) y: u8,
    pub(super) tile_x: u8,
    pub(super) tile_y: u8,
    pub(super) offset_x: u8,
    pub(super) offset_y: u8,
    pub(super) dx: i8,
    pub(super) dy: i8,
    #[cfg(test)]
    sprite: u8,
    #[cfg(not(test))]
    pose: PlayerPose,
    #[cfg(not(test))]
    action: Action,
    #[cfg(test)]
    pub(super) action: u8,
    pub(super) age: u8,
    pub(super) drift: i8,
    #[cfg(test)]
    facing: i8,
    #[cfg(not(test))]
    facing: Facing,
}

impl PlayerMotion {
    pub(super) const fn place_at_spawn(&mut self) {
        self.x = 60;
        self.y = 32;
    }
    pub(super) const fn align_at_spawn(&mut self) {
        [self.tile_x, self.tile_y] = [7, 2];
        [self.offset_x, self.offset_y] = [7, 0];
    }
}

// The comparison harness addresses both the original flat fields and RAM bytes.
#[cfg(test)]
impl std::ops::Deref for GameState {
    type Target = PlayerMotion;
    fn deref(&self) -> &PlayerMotion {
        &self.motion
    }
}
#[cfg(test)]
impl std::ops::DerefMut for GameState {
    fn deref_mut(&mut self) -> &mut PlayerMotion {
        &mut self.motion
    }
}
#[cfg(test)]
impl<I: std::slice::SliceIndex<[u8]>> std::ops::Index<I> for GameState {
    type Output = I::Output;
    fn index(&self, index: I) -> &Self::Output {
        &bytemuck::bytes_of(self)[index]
    }
}
#[cfg(test)]
impl<I: std::slice::SliceIndex<[u8]>> std::ops::IndexMut<I> for GameState {
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut bytemuck::bytes_of_mut(self)[index]
    }
}
#[cfg(test)]
impl GameState {
    pub(super) fn iter(&self) -> std::slice::Iter<'_, u8> {
        self[..].iter()
    }
    pub(super) fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> {
        self[..].iter_mut()
    }
}

impl GameState {
    pub(super) const fn player_sprite(&self) -> super::assets::SpriteId {
        #[cfg(test)]
        {
            super::assets::SpriteId::from_code(self.motion.sprite)
        }
        #[cfg(not(test))]
        {
            self.motion.pose.sprite()
        }
    }

    pub(super) const fn set_pose(&mut self, pose: PlayerPose) {
        #[cfg(test)]
        {
            self.motion.sprite = pose.sprite().code();
        }
        #[cfg(not(test))]
        {
            self.motion.pose = pose;
        }
    }

    pub(super) const PLAYER_SLOTS: u8 = 4;

    pub(super) const fn finish_bonus(&mut self) {
        #[cfg(test)]
        {
            self.bonus_done = self.bonus_done.wrapping_add(1);
        }
        #[cfg(not(test))]
        {
            self.bonus_done = true;
        }
    }

    pub(super) const fn bonus_finished(&self) -> bool {
        #[cfg(test)]
        {
            self.bonus_done != 0
        }
        #[cfg(not(test))]
        {
            self.bonus_done
        }
    }

    pub(super) const fn action(&self) -> Action {
        #[cfg(not(test))]
        {
            self.motion.action
        }
        #[cfg(test)]
        match self.motion.action {
            0 => Action::Walk,
            1 => Action::Climb,
            2 => Action::Jump,
            3 => Action::Fall,
            _ => Action::Ride,
        }
    }

    pub(super) const fn set_action(&mut self, action: Action) {
        #[cfg(not(test))]
        {
            self.motion.action = action;
        }
        #[cfg(test)]
        {
            self.motion.action = action as u8;
        }
    }

    // The oracle stores one row per attribute rather than one record per hen.
    #[cfg(not(test))]
    pub(super) const fn hen(&self, index: usize) -> Hen {
        self.hens[index]
    }
    #[cfg(test)]
    pub(super) fn hen(&self, index: usize) -> Hen {
        Hen {
            x: self.hen_bytes[0][index],
            y: self.hen_bytes[1][index],
            col: self.hen_bytes[2][index],
            row: self.hen_bytes[3][index],
            phase: HenPhase::from_byte(self.hen_bytes[4][index]),
            pose: super::hen::HenPose::ALL[usize::from(self.hen_bytes[5][index])],
            direction: match self.hen_bytes[6][index] {
                0 => Direction::Idle,
                bit => Direction::from_bit(bit).expect("invalid hen direction"),
            },
        }
    }

    pub(super) const fn set_hen(&mut self, index: usize, hen: Hen) {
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
            self.hen_bytes[4][index] = hen.phase.byte();
            self.hen_bytes[5][index] = hen.pose as u8;
            self.hen_bytes[6][index] = hen.direction as u8;
        }
    }

    pub(super) const fn has_lift(&self) -> bool {
        #[cfg(test)]
        {
            self.lifts != 0
        }
        #[cfg(not(test))]
        {
            self.lifts
        }
    }

    pub(super) const fn request_life(&mut self) {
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

    pub(super) fn player_slot(player: u8) -> usize {
        assert!(player < Self::PLAYER_SLOTS);
        usize::from(player)
    }

    pub(super) const fn score_origin(&self) -> u8 {
        #[cfg(test)]
        {
            self.score_x
        }
        #[cfg(not(test))]
        {
            Self::panel_origin(self.player) - 14
        }
    }

    pub(super) const fn panel_origin(player: u8) -> u8 {
        27 + 34 * player
    }

    pub(super) const fn level_number(&self) -> u8 {
        self.level.wrapping_add(1)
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
            self.lives[Self::player_slot(player)]
        }
        #[cfg(not(test))]
        {
            self.records[Self::player_slot(player)].lives
        }
    }

    pub(super) fn active_lives_mut(&mut self) -> &mut u8 {
        #[cfg(test)]
        {
            &mut self.lives[Self::player_slot(self.player)]
        }
        #[cfg(not(test))]
        {
            &mut self.active_record_mut().lives
        }
    }

    pub(super) fn load_turn(&mut self) {
        #[cfg(test)]
        {
            self.level = self.levels[Self::player_slot(self.player)];
        }
        #[cfg(not(test))]
        {
            self.level = self.active_record().level;
        }
        let turn = self.active_record().turn;
        self.score = turn.score;
        self.bonus = turn.bonus;
        self.bonus_done = turn.bonus_done;
    }

    pub(super) fn save_turn(&mut self) {
        #[cfg(test)]
        {
            self.levels[Self::player_slot(self.player)] = self.level;
        }
        #[cfg(not(test))]
        {
            self.active_record_mut().level = self.level;
        }
        self.active_record_mut().turn = super::player::Turn {
            score: self.score,
            bonus: self.bonus,
            bonus_done: self.bonus_done,
        };
    }

    pub(super) fn active_record(&self) -> &PlayerRecord {
        &self.records[Self::player_slot(self.player)]
    }

    pub(super) fn active_record_mut(&mut self) -> &mut PlayerRecord {
        &mut self.records[Self::player_slot(self.player)]
    }

    pub(super) const fn record_death(&mut self) {
        #[cfg(test)]
        {
            self.dead = self.dead.wrapping_add(1);
        }
        #[cfg(not(test))]
        {
            self.life = LifeState::Dead;
        }
    }

    pub(super) const fn revive(&mut self) {
        #[cfg(test)]
        {
            self.dead = 0;
        }
        #[cfg(not(test))]
        {
            self.life = LifeState::Alive;
        }
    }

    pub(super) const fn is_dead(&self) -> bool {
        #[cfg(test)]
        {
            self.dead != 0
        }
        #[cfg(not(test))]
        {
            matches!(self.life, LifeState::Dead)
        }
    }

    #[cfg(not(test))]
    pub(super) const fn facing(&self) -> Facing {
        self.motion.facing
    }
    #[cfg(test)]
    pub(super) fn facing(&self) -> Facing {
        match self.motion.facing.cmp(&0) {
            std::cmp::Ordering::Less => Facing::Left,
            std::cmp::Ordering::Equal => Facing::Front,
            std::cmp::Ordering::Greater => Facing::Right,
        }
    }

    pub(super) const fn face(&mut self, facing: Facing) {
        #[cfg(test)]
        {
            self.motion.facing = facing as i8;
        }
        #[cfg(not(test))]
        {
            self.motion.facing = facing;
        }
    }

    pub(super) fn pickup_position(&self) -> (u8, u8) {
        (
            self.motion.tile_x,
            self.motion
                .tile_y
                .wrapping_add(u8::from(self.motion.offset_y >= 4)),
        )
    }
}

// The two yellow inks look identical but XOR differently over other sprites.
#[derive(Clone, Copy, PartialEq, Eq, bytemuck::Zeroable)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct SpriteColour(u8);

impl SpriteColour {
    pub(super) const YELLOW: Self = Self(2);
    pub(super) const MAGENTA: Self = Self(8);
    pub(super) const GREEN: Self = Self(10);
    pub(super) const ALT_YELLOW: Self = Self(32);
    pub(super) const CYAN: Self = Self(128);

    pub(super) const fn mask(self, pixel: usize) -> u8 {
        self.0 >> (pixel % 2)
    }
}
