//! Working state for the active turn. Test-only fields and byte access preserve the reference memory layout.

//! Live gameplay state. Only the differential tests need the original byte layout.
#[cfg(test)]
use super::actors::{Direction, HenPhase};
use super::actors::{Duck, Hen, Lift, Schedule};
use super::{
    Ranking, Score,
    board::Board,
    input::Controls,
    player::{PlayerPose, PlayerRecord},
    rng::GameRng,
};
use bytemuck::Zeroable;
/// Latched outcome checked after actor updates.
#[cfg(not(test))]
#[repr(u8)]
#[derive(Clone, Copy, Default, PartialEq, Eq, Zeroable)]
enum LifeState {
    #[default]
    Alive,
    Dead,
}

type PlayerRecords = [PlayerRecord; GameState::PLAYER_SLOTS as usize];

/// Motion rule selected before displacement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Zeroable)]
#[repr(u8)]
pub(super) enum Action {
    Walk,
    Climb,
    Jump,
    Fall,
    Ride,
}

/// Sprite orientation independent of velocity.
#[derive(Clone, Copy, PartialEq, Eq, Zeroable)]
#[repr(i8)]
pub(super) enum Facing {
    Left = -1,
    Front = 0,
    Right = 1,
}

/// Board, actors, active turn, player records and packed image.
#[cfg_attr(test, repr(C), derive(bytemuck::Pod))]
#[derive(Clone, Copy, Zeroable, PartialEq, Eq)]
pub(super) struct GameState {
    #[cfg(test)]
    pub(super) clock: [u8; 2],
    #[cfg(test)]
    system: [u8; 25],
    #[cfg(test)]
    pub(super) menu_depth: u8,
    /// Remaining scheduled clock slots suppressed by grain.
    pub(super) freeze: u8,
    /// Decimal hundreds, tens and units in display order.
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
    /// Completed groups of eight layouts in the current level byte.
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

/// Wrapped pixel coordinates, tile indices, sub-tile offsets and signed step deltas.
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
    /// Wrapping action age used by jump and fall acceleration.
    pub(super) age: u8,
    /// Horizontal velocity retained across airborne steps.
    pub(super) drift: i8,
    #[cfg(test)]
    facing: i8,
    #[cfg(not(test))]
    facing: Facing,
}

impl PlayerMotion {
    /// Set starting coordinates for the new player.
    pub(super) const fn place_at_spawn(&mut self) {
        self.x = 60;
        self.y = 32;
    }

    /// Reset alignment for the first movement step.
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
    /// Expose the test image as bytes for the oracle.
    fn index(&self, index: I) -> &Self::Output {
        &bytemuck::bytes_of(self)[index]
    }
}
#[cfg(test)]
impl<I: std::slice::SliceIndex<[u8]>> std::ops::IndexMut<I> for GameState {
    /// Allow reference writes into the test memory layout.
    fn index_mut(&mut self, index: I) -> &mut Self::Output {
        &mut bytemuck::bytes_of_mut(self)[index]
    }
}
#[cfg(test)]
impl GameState {
    /// Iterate over the comparison image in address order.
    pub(super) fn iter(&self) -> std::slice::Iter<'_, u8> {
        self[..].iter()
    }

    /// Visit writable bytes of the comparison image.
    pub(super) fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> {
        self[..].iter_mut()
    }
}

impl GameState {
    /// Select the currently displayed player image.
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

    /// Store the frame used for both drawing and XOR erasure.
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

    /// Latch completion so the decimal bonus cannot underflow.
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

    /// Test the bonus completion latch.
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

    /// Read the active movement rule.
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

    /// Select the next movement rule.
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
    /// Read one actor by slot.
    #[cfg(not(test))]
    pub(super) const fn hen(&self, index: usize) -> Hen {
        self.hens[index]
    }

    /// Reconstruct one hen from reference arrays.
    #[cfg(test)]
    pub(super) fn hen(&self, index: usize) -> Hen {
        Hen {
            x: self.hen_bytes[0][index],
            y: self.hen_bytes[1][index],
            col: self.hen_bytes[2][index],
            row: self.hen_bytes[3][index],
            phase: HenPhase::from_byte(self.hen_bytes[4][index]),
            pose: super::actors::HenPose::ALL[usize::from(self.hen_bytes[5][index])],
            direction: match self.hen_bytes[6][index] {
                0 => Direction::Idle,
                bit => Direction::from_bit(bit).expect("invalid hen direction"),
            },
        }
    }

    /// Store a hen in the selected representation.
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

    /// Whether the layout includes moving platforms.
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

    /// Latch an award until the actor update.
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

    /// Consume a pending life award exactly once.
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

    /// Convert a zero-based player identifier to a record index.
    pub(super) fn player_slot(player: u8) -> usize {
        assert!(player < Self::PLAYER_SLOTS);
        usize::from(player)
    }

    /// Horizontal start of the active score.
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

    /// Horizontal anchor for a zero-based player panel.
    pub(super) const fn panel_origin(player: u8) -> u8 {
        27 + 34 * player
    }

    /// Convert to a displayed number with byte wrap.
    pub(super) const fn level_number(&self) -> u8 {
        self.level.wrapping_add(1)
    }

    /// Restore five lives and level zero in all four slots.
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

    /// Read the remaining lives for one slot.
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

    /// Borrow the current life counter for an award or loss.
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

    /// Restore level, score and bonus before rebuilding a turn.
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

    /// Persist active level, score and bonus before changing players.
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

    /// Borrow the current player’s progress.
    pub(super) fn active_record(&self) -> &PlayerRecord {
        &self.records[Self::player_slot(self.player)]
    }

    /// Update the current player’s progress.
    pub(super) fn active_record_mut(&mut self) -> &mut PlayerRecord {
        &mut self.records[Self::player_slot(self.player)]
    }

    /// Latch a fatal event for the end-of-frame check.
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

    /// Clear the death latch before play resumes.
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

    /// Whether any fatal event has been recorded.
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

    /// Read the typed orientation.
    #[cfg(not(test))]
    pub(super) const fn facing(&self) -> Facing {
        self.motion.facing
    }

    /// Decode orientation from the sign of the reference byte.
    #[cfg(test)]
    pub(super) fn facing(&self) -> Facing {
        match self.motion.facing.cmp(&0) {
            std::cmp::Ordering::Less => Facing::Left,
            std::cmp::Ordering::Equal => Facing::Front,
            std::cmp::Ordering::Greater => Facing::Right,
        }
    }

    /// Set orientation without changing motion.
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

    /// Round the vertical tile up at half height while retaining the current column.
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
/// Mode 2 XOR mask for the left pixel in a pair.
#[derive(Clone, Copy, PartialEq, Eq, bytemuck::Zeroable)]
#[cfg_attr(test, repr(transparent), derive(bytemuck::Pod))]
pub(super) struct SpriteColour(u8);

impl SpriteColour {
    pub(super) const YELLOW: Self = Self(2);
    pub(super) const MAGENTA: Self = Self(8);
    pub(super) const GREEN: Self = Self(10);
    pub(super) const ALT_YELLOW: Self = Self(32);
    pub(super) const CYAN: Self = Self(128);

    /// Shift to the interleaved bit positions of the selected pixel.
    pub(super) const fn mask(self, pixel: usize) -> u8 {
        self.0 >> (pixel % 2)
    }
}
