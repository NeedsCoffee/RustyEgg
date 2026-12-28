//! Native dispatcher for one phase at a time. The parent scheduler owns all waits and service responses.

//! Fixed cycle costs include the original call and branch overhead.
//! Variable costs preserve frame pacing and audio offsets. Test-only writes
//! mirror the interpreter's registers and stack for bytewise comparison.
#[cfg(not(test))]
use super::phase::Phase::{
    self, AnnouncePlayer, ApplyBinding, AskUp, Attract, AwardBonus, BeginBinding, Boot,
    CheckControl, CheckDeath, CheckKeyboard, CheckLevel, CheckPause, CheckQuit, CheckRedefine,
    CheckResume, CheckShift, CheckStart, CheckUnpause, ChoosePlayers, ClearEscape, ClearGameOver,
    CollectEgg, CollectGrain, CommitScore, Configured, ContinueBonus, CopyName, Death, DeathSound,
    Delay, Demo, DisableEscape, EndDemo, EndMovementSound, EnterScore, FirstEnvelope, FlushKeys,
    FourPlayers, HighScores, Initialise, Input, KeyDemo, KeyDemoWait, KeyInstructions, KeyWait,
    KeyboardRequest, ListBindings, LoseLife, MenuDelay, MenuInput, Move, NextLevel, NextNote,
    NextPlayer, OnePlayer, PlacePlayer, PlayFootstep, PollPlayers, PollResume, PollWhilePaused,
    RankScore, ReadClock, ReadControls, ReadName, Ready, Redefine, RejectBinding, RestartTitle,
    RetirePlayer, ScanControl, ScanKeyboard, ScanShift, ScoreDemo, ScoreDemoWait,
    ScoreInstructions, ScoreWait, SetPalette, ShowBindings, ShowRanking, Spawn, StartBonus,
    StartDelay, StartLevel, StartPlayers, StartTimeout, SystemRequest, ThreePlayers, TwoPlayers,
    UpdateActors, ValidateBinding,
};
#[cfg(test)]
use super::phase::Phase::{self, *};

use super::{
    Game, Note, Request,
    actors::{Direction, Hen, HenPhase, Update},
    assets::{Caption, DEATH_NOTES, LAYOUT_COUNT, LAYOUTS, PALETTE, Sprite},
    board::{Board, Pickup, Tile},
    player::PlayerPose,
    state::{Action, Facing},
};
use requests::FixedKey;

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
/// Subtract a probe offset with the original extra pixel on underflow.
fn probe_height(y: u8, offset: u8) -> u8 {
    y.checked_sub(offset)
        .unwrap_or_else(|| u8::MAX - (offset - y))
}

// The incoming carry affects the test snapshot, but cannot reach bit six.
/// Advance the shared feedback register and account for its fixed cost.
fn random_byte(g: &mut Game) -> u8 {
    #[cfg(test)]
    {
        let seed = g.state.rng.seed();
        let feedback = (g.state.rng.byte() & 72) + 56;
        snapshot!(g, a = (feedback + u8::from(g.c)) << 2, c = seed >> 31 != 0);
    }
    let byte = g.state.rng.advance();
    #[cfg(test)]
    g.nz(byte);
    g.cycles += 37;
    byte
}

mod actors;
mod controls;
mod countdown;
mod drawing;
mod frame;
mod menu;
mod movement;
mod requests;
mod round;
mod scores;
mod sound;
mod stages;
mod terrain;
mod timing;
#[cfg(test)]
#[path = "../../tests/game/trace_sites.rs"]
mod trace_sites;
pub(super) use menu::advance_delay;
use movement::collect;
#[cfg(test)]
use movement::move_player;

use round::spawn;
#[cfg(test)]
use sound::movement_sound;

use super::mode2::PixelPosition;
/// Convert game coordinates while mirroring the reference screen pointer in tests.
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

/// Resolve image data and charge the original metadata lookup.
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
/// Execute one engine phase, rejecting host-owned or interpreter-only destinations.
pub(super) fn run(g: &mut Game, phase: Phase) -> Phase {
    #[cfg(test)]
    trace_entry(g, phase);
    match phase {
        ShowBindings | Redefine => controls::display_bindings(g, phase),
        ListBindings => controls::list_bindings(g),
        BeginBinding => controls::begin_binding(g),
        AskUp => controls::start_binding(g, 0),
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
        PollWhilePaused => call(g, CheckUnpause, controls::poll_while_paused),
        CheckUnpause => controls::check_unpause(g),
        ReadControls => controls::read_controls(g),
        ApplyBinding => controls::apply_binding(g),
        // Host pacing covers the wait. Reading and resetting takes 44 cycles plus six to resume.
        ReadClock => g.transition(CheckDeath, 50),
        Input => frame::poll_pause(g),
        Move => call(g, PlayFootstep, movement::move_player),
        PlayFootstep => call(g, UpdateActors, sound::movement_sound),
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
        EnterScore => call(g, ShowRanking, |_| RankScore),
        ShowRanking => round::show_ranking(g),
        RetirePlayer => round::retire_player(g),
        NextPlayer => round::next_player(g),
        PlacePlayer => round::place_player(g),
        StartBonus | ContinueBonus => countdown::check_bonus(g, phase),
        AwardBonus => countdown::award_bonus(g),
        RankScore => scores::rank_score(g),
        FlushKeys => scores::flush_keys(g),
        DisableEscape => scores::disable_escape(g),
        ReadName => scores::request_name(g),
        CopyName => scores::copy_name(g),
        DeathSound | NextNote => sound::play_death_note(g, phase),
        Boot => menu::boot(g),
        Initialise => menu::initialise(g),
        FirstEnvelope => configure_envelopes(g),
        SetPalette => menu::set_palette(g),
        ChoosePlayers => menu::choose_players(g),
        StartTimeout => menu::start_timeout(g),
        PollPlayers => menu::poll_players(g),
        OnePlayer => menu::check_player_count(g, 1, Some((FixedKey::Two, TwoPlayers))),
        TwoPlayers => menu::check_player_count(g, 2, Some((FixedKey::Three, ThreePlayers))),
        ThreePlayers => menu::check_player_count(g, 3, Some((FixedKey::Four, FourPlayers))),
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
        EndDemo => end_demo(g),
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

/// Charge setup for envelopes already available to the mixer.
const fn configure_envelopes(g: &mut Game) -> Phase {
    g.cycles += 36;
    SetPalette
}

/// Restore interpreter-visible entry effects for specialised phases.
#[cfg(test)]
fn trace_entry(g: &mut Game, phase: Phase) {
    match phase {
        FirstEnvelope => trace_envelopes(g),
        ReadClock => frame::trace_clock(g),
        _ => {}
    }
}

/// Mirror all three envelope submissions in the test image.
#[cfg(test)]
fn trace_envelopes(g: &mut Game) {
    // Audio uses preconfigured envelopes. Preserve the cost of all three writes.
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
}

/// Consume the screen destination saved before demo placement.
fn end_demo(g: &mut Game) -> Phase {
    let next = std::mem::take(&mut g.pending.demo).resume();
    g.transition(next, 6)
}

/// Charge subroutine entry and retain the return address only for comparison.
fn call(g: &mut Game, _resume: Phase, run_phase: impl FnOnce(&mut Game) -> Phase) -> Phase {
    #[cfg(test)]
    g.trace_call(_resume);
    g.cycles += 6;
    run_phase(g)
}

#[cfg(test)]
#[path = "../../tests/game/native.rs"]
mod tests;
