//! Fixed cycle costs include the original call and branch overhead.
//! Variable costs preserve frame pacing and audio offsets. Test-only writes
//! mirror the interpreter's registers and stack for bytewise comparison.
use super::phase::Phase::{self, *};

use super::{
    Game, Note, Request,
    assets::{Caption, DEATH_NOTES, LAYOUTS, PALETTE, Sprite},
    board::{Board, Pickup, Tile},
    hen::{Direction, Hen, HenPhase},
    player::PlayerPose,
    schedule::Update,
    state::{Action, Facing},
};
// Omit register expressions entirely from production, including reads
// of registers that exist only in the reference build.
macro_rules! snapshot {
    ($game:ident, $($field:ident = $value:expr),+ $(,)?) => {
        #[cfg(test)]
        { $($game.$field = $value;)+ }
    };
}

// In production this expands to the ordinary function call. Only the
// differential harness needs the address of the corresponding BBC call.
macro_rules! traced {
    ($address:expr, $routine:ident($game:ident $($args:tt)*)) => {{
        #[cfg(test)]
        { $game.invoke($address, |$game| $routine($game $($args)*)) }
        #[cfg(not(test))]
        { $routine($game $($args)*) }
    }};
}

// Some routines contain several calls relative to the caller's trace site.
// Nested calls must restore that base before the next snapshot.
macro_rules! at_site {
    ($game:ident, $site:expr, $expr:expr) => {{
        #[cfg(test)]
        let previous = std::mem::replace(&mut $game.trace_site, $site);
        let result = $expr;
        #[cfg(test)]
        {
            $game.trace_site = previous;
        }
        result
    }};
}

// At the bottom edge the BBC game offsets a wrapped probe by one extra pixel.
fn probe_height(y: u8, offset: u8) -> u8 {
    y.checked_sub(offset)
        .unwrap_or_else(|| u8::MAX - (offset - y))
}

mod actors;
mod bonus;
mod controls;
mod countdown;
mod drawing;
mod frame;
mod menu;
mod movement;
mod players;
mod requests;
mod round;
mod scores;
mod sound;
mod sprite;
mod stages;
mod terrain;
mod timing;
#[cfg(test)]
mod trace_sites;
pub(super) use menu::advance_delay;
use movement::collect;
#[cfg(test)]
use movement::move_player;

use round::spawn;
#[cfg(test)]
use sound::movement_sound;

use super::mode2::PixelPosition;
fn pixel_position(g: &mut Game, x: u8, y: u8) -> PixelPosition {
    let position = PixelPosition::from_game(x, y);
    g.cycles += 152;
    #[cfg(test)]
    {
        let offset = position.offset;
        let y = usize::from(u8::MAX - y);
        g.x = x;
        g.y = y as u8;
        g.state.screen_ptr = (0x3000 + offset as u16).to_le_bytes();
        g.state.scanline = (y % 8) as u8;
        g.state.half_pixel = x % 2;
        g.state.text_column = (super::mode2::column_offset(usize::from(x)) >> 8) as u8;
        g.c = false;
        g.a = g.nz(g.state.screen_ptr[1]);
    }
    position
}
fn select_sprite(g: &mut Game, sprite: super::assets::SpriteId) -> &'static Sprite {
    g.cycles += 91;
    let image = sprite.image();
    #[cfg(test)]
    {
        g.state.width = (image.stride * 8) as u8;
        g.state.stride = image.stride as u8;
        g.state.height = (image.rows.len() / image.stride) as u8;
        g.c = true;
        g.state.source = image.address.to_le_bytes();
        g.x = g.state.source[0];
        g.y = 3;
        g.a = g.nz(g.state.source[1]);
    }
    image
}
// Host-visible stops include audio queue stalls, player input, timer waits
// and the two bonus-countdown presentation boundaries.
pub(super) fn run(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        ShowBindings | Redefine => controls::display_bindings(g, phase),
        ListBindings => controls::list_bindings(g),
        BeginBinding => controls::begin_binding(g),
        AskUp => controls::begin_key_selection(g),
        ScanShift => controls::scan_modifier(g, super::input::Modifier::Shift),
        ScanControl => controls::scan_modifier(g, super::input::Modifier::Control),
        CheckShift => controls::check_modifier(g, super::input::Modifier::Shift),
        CheckControl => controls::check_modifier(g, super::input::Modifier::Control),
        ScanKeyboard => controls::scan_keyboard(g),
        CheckKeyboard => controls::check_keyboard(g),
        ValidateBinding => controls::validate_binding(g),
        RejectBinding => controls::reject_binding(g),
        PollResume => controls::poll_resume(g),
        CheckPause => controls::check_pause_key(g, controls::PauseCheck::Pause),
        CheckResume => controls::check_pause_key(g, controls::PauseCheck::Resume),
        CheckQuit => controls::check_pause_key(g, controls::PauseCheck::Quit),
        PollWhilePaused => controls::poll_while_paused(g),
        CheckUnpause => controls::check_unpause(g),
        ReadControls => controls::read_controls(g),
        ApplyBinding => controls::apply_binding(g),
        ReadClock => frame::read_clock(g),
        Input => frame::poll_pause(g),
        Move => {
            #[cfg(test)]
            g.trace_call(PlayFootstep);
            g.cycles += 6;
            movement::move_player(g)
        }
        PlayFootstep => {
            #[cfg(test)]
            g.trace_call(UpdateActors);
            g.cycles += 6;
            sound::movement_sound(g)
        }
        UpdateActors => frame::update_actors(g),
        CheckDeath => frame::check_death(g),
        CheckLevel => frame::check_level(g),
        AnnouncePlayer => round::announce_player(g),
        Ready => round::ready(g),
        StartLevel => round::start_level(g),
        ClearEscape => round::clear_escape(g, Input),
        ClearGameOver => round::clear_escape(g, EnterScore),
        NextLevel => round::next_level(g),
        Death => round::begin_death(g),
        LoseLife => round::lose_life(g),
        EnterScore => {
            #[cfg(test)]
            g.trace_call(ShowRanking);
            g.cycles += 6;
            RankScore
        }
        ShowRanking => round::show_ranking(g),
        RetirePlayer => round::retire_player(g),
        NextPlayer => round::next_player(g),
        PlacePlayer => round::place_player(g),
        StartBonus | ContinueBonus => bonus::check_bonus(g, phase),
        AwardBonus => bonus::award_bonus(g),
        RankScore => scores::rank_score(g),
        FlushKeys => scores::flush_keys(g),
        DisableEscape => scores::disable_escape(g),
        ReadName => scores::request_name(g),
        CopyName => scores::copy_name(g),
        DeathSound | NextNote => sound::play_death_note(g, phase),
        Boot => menu::boot(g),
        Initialise => menu::initialise(g),
        FirstEnvelope => {
            // Audio uses preconfigured envelopes. Preserve the cost of all three writes.
            #[cfg(test)]
            for (x, next) in [
                (209, SecondEnvelope),
                (223, ThirdEnvelope),
                (237, SetPalette),
            ] {
                g.x = x;
                g.y = 47;
                g.a = g.nz(8);
                g.call(next.address() - 1);
                g.resume();
            }
            g.cycles += 36;
            SetPalette
        }
        SetPalette => menu::set_palette(g),
        ChoosePlayers => menu::choose_players(g),
        StartTimeout => menu::start_timeout(g),
        PollPlayers => menu::poll_players(g),
        OnePlayer => menu::check_player_count(g, 1, Some((requests::FixedKey::Two, TwoPlayers))),
        TwoPlayers => {
            menu::check_player_count(g, 2, Some((requests::FixedKey::Three, ThreePlayers)))
        }
        ThreePlayers => {
            menu::check_player_count(g, 3, Some((requests::FixedKey::Four, FourPlayers)))
        }
        FourPlayers => menu::check_player_count(g, 4, None),
        StartPlayers => menu::start_players(g),
        Attract => menu::attract(g),
        HighScores => menu::display_high_scores(g),
        ScoreInstructions => menu::show_instructions(g, super::phase::DemoScreen::Scores),
        KeyInstructions => menu::show_instructions(g, super::phase::DemoScreen::Keys),
        ScoreDemo => menu::begin_demo(g, super::phase::DemoScreen::Scores),
        KeyDemo => menu::begin_demo(g, super::phase::DemoScreen::Keys),
        ScoreWait => menu::wait_for_start(g, super::phase::MenuWait::Scores),
        ScoreDemoWait => menu::wait_for_start(g, super::phase::MenuWait::ScoreDemo),
        KeyWait => menu::wait_for_start(g, super::phase::MenuWait::Keys),
        KeyDemoWait => menu::wait_for_start(g, super::phase::MenuWait::KeyDemo),
        Demo => menu::demo(g),
        CheckStart => menu::check_start(g),
        CheckRedefine => menu::check_redefine(g),
        RestartTitle => {
            g.cycles += 3;
            HighScores
        }
        MenuInput => menu::menu_input(g),
        StartDelay => menu::start_delay(g),
        EndMovementSound => g.transition(UpdateActors, 6),
        CommitScore => g.transition(ShowRanking, 6),
        EndDemo => {
            let next = std::mem::take(&mut g.pending.demo).resume();
            g.transition(next, 6)
        }
        CollectEgg | CollectGrain => collect(g),
        Spawn => spawn(g),
        MenuDelay | SystemRequest | KeyboardRequest | Configured | Delay => {
            unreachable!("handled by the host")
        }
        #[cfg(test)]
        AskRight | SaveRight | AskLeft | SaveLeft | AskDown | SaveDown | SaveUp | AskJump
        | SaveJump | CompareKey | NextKey | AcceptBinding | PollPause | MovePlayer
        | MovementSound | CheckClock | EndClock | PollStart | Configure | PlayerPrompt | Title
        | SecondEnvelope | ThirdEnvelope | ReadLeft | ReadDown | ReadUp | ReadJump
        | EndControls | PollBinding | DisplayByte | TestReturn | Interpreter(_) => {
            unreachable!("oracle only")
        }
    }
}

#[cfg(test)]
mod tests;
