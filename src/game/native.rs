//! Fixed cycle costs include the original call and branch overhead.
//! Variable costs preserve frame pacing and audio offsets. Test-only writes
//! mirror the interpreter's registers and stack for bytewise comparison.
use super::phase::Phase::{self, *};

use super::{
    Game, Note, Request,
    assets::{Caption, DEATH_NOTES, LAYOUTS, PALETTE, SPRITES, Sprite},
    state::{Action, Direction, Hen, Pickup, Tile},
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

// At the bottom edge the BBC game offsets a wrapped probe by one extra pixel.
fn probe_height(y: u8, offset: u8) -> u8 {
    let (height, wrapped) = y.overflowing_sub(offset);
    height.wrapping_sub(u8::from(wrapped))
}

mod actors;
mod bonus;
mod controls;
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
mod timing;
use bonus::run_bonus;
use controls::run_controls;
use frame::run_frame;
pub(super) use menu::advance_delay;
use menu::menu;
use movement::collect;
#[cfg(test)]
use movement::move_player;

use round::run_round;
use round::spawn;
use scores::score_entry;
#[cfg(test)]
use sound::movement_sound;
use sound::run_sound;

// Mode 2 packs two pixels per byte and eight scan lines per band.
struct PixelPosition {
    offset: usize,
    half: u8,
}
fn pixel_position(g: &mut Game, x: u8, y: u8) -> PixelPosition {
    let y = usize::from(!y);
    let column = usize::from(x / 2) * 8;
    let offset = y / 8 * 640 + y % 8 + column;
    g.cycles += 152;
    #[cfg(test)]
    {
        g.x = x;
        g.y = y as u8;
        g.state.screen_ptr = (0x3000 + offset as u16).to_le_bytes();
        g.state.scanline = (y % 8) as u8;
        g.state.half_pixel = x % 2;
        g.state.text_column = (column >> 8) as u8;
        g.c = false;
        g.a = g.nz(g.state.screen_ptr[1]);
    }
    PixelPosition {
        offset,
        half: x % 2,
    }
}
fn select_sprite(g: &mut Game, sprite: u8) -> &'static Sprite {
    g.cycles += 91;
    let image = &SPRITES[usize::from(sprite) - 1];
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
        ShowBindings | Redefine | BeginBinding | AskUp | ScanShift | CheckShift | ScanControl
        | CheckControl | ScanKeyboard | CheckKeyboard | ValidateBinding | RejectBinding
        | ListBindings | CheckPause | PollResume | CheckResume | CheckQuit | PollWhilePaused
        | CheckUnpause | ReadControls | ApplyBinding => run_controls(g, phase),
        EndMovementSound => g.transition(UpdateActors, 6),
        CommitScore => g.transition(ShowRanking, 6),
        EndDemo => {
            let next = g.pending.demo.take().expect("demo screen");
            g.transition(next, 6)
        }
        ReadClock => run_frame(g, phase),
        CollectEgg | CollectGrain => collect(
            g,
            if phase == CollectGrain {
                Pickup::Grain
            } else {
                Pickup::Egg
            },
        ),
        RankScore | FlushKeys | DisableEscape | ReadName | CopyName => score_entry(g, phase),
        AnnouncePlayer | Ready | StartLevel | ClearEscape | ClearGameOver => run_round(g, phase),
        Input | Move | PlayFootstep | UpdateActors | CheckDeath | CheckLevel => run_frame(g, phase),
        StartBonus | ContinueBonus | AwardBonus => run_bonus(g, phase),
        NextLevel | Death | LoseLife | EnterScore | ShowRanking | RetirePlayer | NextPlayer => {
            run_round(g, phase)
        }
        Boot | Initialise | FirstEnvelope | SetPalette | ChoosePlayers | StartTimeout
        | PollPlayers | OnePlayer | TwoPlayers | ThreePlayers | FourPlayers | StartPlayers
        | Attract | HighScores | ScoreInstructions | ScoreWait | ScoreDemo | ScoreDemoWait
        | KeyInstructions | KeyWait | KeyDemo | KeyDemoWait | Demo | CheckStart | CheckRedefine
        | RestartTitle | MenuInput | StartDelay => menu(g, phase),
        Spawn => spawn(g),
        PlacePlayer => run_round(g, phase),
        DeathSound | NextNote => run_sound(g, phase),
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
