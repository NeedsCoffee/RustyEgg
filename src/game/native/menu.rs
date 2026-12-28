//! Boot and attract-mode continuations allow keyboard waits and demos to span multiple host steps.

use super::super::{
    input::Bindings,
    phase::{DemoScreen, MenuWait},
};
use super::Caption;
use super::Game;
use super::PALETTE;
#[cfg(not(test))]
use super::Phase::{
    self, AnnouncePlayer, Attract, CheckRedefine, CheckStart, ChoosePlayers, Configured, Demo,
    FirstEnvelope, HighScores, MenuDelay, MenuInput, OnePlayer, PollPlayers, Redefine,
    ScoreInstructions, ShowBindings, Spawn, StartDelay, StartPlayers, StartTimeout,
};
#[cfg(test)]
use super::Phase::{self, *};
use super::drawing::draw_caption;
use super::random_byte;
use super::requests::{FixedKey, await_host, poll_key, wait};
use super::scores::{seed_scores, show_scores};
use super::stages::{draw_level, draw_title, initialise_players, instructions, title_screen};
use super::timing;
#[cfg(test)]
use super::trace_sites as sites;

// Boot, player selection and attract-mode screens. OS key scans may
// yield to the host, so resume at the exact poll following each wait.
/// Request keyboard configuration before setting up the display.
pub(super) fn boot(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(Attract);
    g.cycles += 6;
    snapshot!(g, a = 140, x = 12, y = g.nz(0));
    await_host(g, super::Request::KeyboardBarrier, Configured, 12)
}

/// Write default controls and scores before applying saved records.
pub(super) fn initialise(g: &mut Game) -> Phase {
    #[cfg(test)]
    let mut calls = sites::INIT_DISPLAY.into_iter();
    for byte in super::super::mode2::INITIALISE {
        #[cfg(test)]
        let call = calls.next().unwrap();
        at_site!(g, call, g.emit(byte));
    }
    g.state.bindings = Bindings::DEFAULT_KEYS.into();
    traced!(sites::INITIALISE_TO_SEED_SCORES, seed_scores(g));
    g.cycles += 63;
    FirstEnvelope
}

/// Program logical colours in descending order.
pub(super) fn set_palette(g: &mut Game) -> Phase {
    for (i, &colour) in PALETTE.iter().enumerate().rev() {
        let entry = [u8::try_from(i).unwrap(), colour];
        #[cfg(test)]
        {
            g.state.palette = entry;
        }
        at_site!(
            g,
            sites::SET_PALETTE_SITE_DRAW_CAPTION,
            draw_caption(g, Caption::Palette(entry))
        );
    }
    #[cfg(test)]
    {
        g.state.index = 255;
    }
    #[cfg(test)]
    g.nz(g.state.index);
    g.transition(Attract, 538)
}

/// Show the player count prompt.
pub(super) fn choose_players(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(AnnouncePlayer);
    g.cycles += 6;
    at_site!(
        g,
        sites::CHOOSE_PLAYERS_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::PlayerCount)
    );
    g.cycles += 10;
    StartTimeout
}

/// Start the finite selection poll budget.
pub(super) const fn start_timeout(g: &mut Game) -> Phase {
    g.player_polls = timing::PLAYER_SELECTION_POLLS;
    #[cfg(test)]
    {
        g.state.work[0] = 0;
        g.state.work[1] = 100;
    }
    g.cycles += 10;
    PollPlayers
}

/// Begin checking numeric keys from one.
pub(super) fn poll_players(g: &mut Game) -> Phase {
    poll_key(g, FixedKey::One, OnePlayer)
}

/// Accept the first chosen count or return to attract mode on timeout.
pub(super) fn check_player_count(
    g: &mut Game,
    number: u8,
    following: Option<(FixedKey, Phase)>,
) -> Phase {
    if std::mem::take(&mut g.keyboard.pressed) {
        g.player_polls = 0;
        g.state.player_count = number;
        g.state.active_players = number;
        snapshot!(g, c = false, a = g.nz(48 + number));
        at_site!(g, sites::CHECK_PLAYER_COUNT_SITE_EMIT, g.emit(48 + number));
        g.cycles += 25;
        return wait(g, 5, StartPlayers);
    }
    g.cycles += 5;
    if let Some((key, next)) = following {
        return poll_key(g, key, next);
    }
    g.player_polls -= 1;
    g.cycles += timing::player_poll(g.player_polls);
    #[cfg(test)]
    {
        g.state.work[0] = g.player_polls as u8;
        g.state.work[1] = g.player_polls.div_ceil(256) as u8;
    }
    if g.player_polls != 0 {
        g.cycles += 1;
        return PollPlayers;
    }
    #[cfg(test)]
    {
        // The original timeout discards the player announcement return address.
        let discarded = g.transition(AnnouncePlayer, 0);
        let high = ((discarded.address() - 1) >> 8) as u8;
        g.a = g.nz(high);
    }
    g.cycles += 11;
    Attract
}

/// Prepare records before announcing the first player.
pub(super) fn start_players(g: &mut Game) -> Phase {
    initialise_players(g);
    g.transition(AnnouncePlayer, 0)
}

/// Start the title cycle.
pub(super) fn attract(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(ChoosePlayers);
    g.cycles += 6;
    #[cfg(test)]
    {
        g.state.menu_depth = g.sp;
    }
    traced!(sites::ATTRACT_TO_TITLE_SCREEN, title_screen(g));
    g.cycles += 11;
    HighScores
}

/// Draw the ranking portion of attract mode.
pub(super) fn display_high_scores(g: &mut Game) -> Phase {
    at_site!(
        g,
        sites::DISPLAY_HIGH_SCORES_SITE_EMIT,
        g.emit(super::super::mode2::CLEAR_GRAPHICS)
    );
    traced!(sites::DISPLAY_HIGH_SCORES_TO_DRAW_TITLE, draw_title(g));
    traced!(sites::DISPLAY_HIGH_SCORES_TO_SHOW_SCORES, show_scores(g));
    g.cycles += 20;
    ScoreInstructions
}

/// Add prompts for the current attract screen.
pub(super) fn show_instructions(g: &mut Game, screen: DemoScreen) -> Phase {
    traced!(
        sites::INSTRUCTIONS[usize::from(screen == DemoScreen::Scores)],
        instructions(g)
    );
    snapshot!(g, a = g.nz(30));
    g.attract_wait = 30;
    #[cfg(test)]
    {
        g.state.counter = 30;
    }
    let next = if screen == DemoScreen::Scores {
        MenuWait::Scores
    } else {
        MenuWait::Keys
    };
    wait_for_menu_input(g, next, 17)
}

/// Prepare a timed demo for the selected screen.
pub(super) fn begin_demo(g: &mut Game, screen: DemoScreen) -> Phase {
    snapshot!(g, a = g.nz(20));
    g.attract_wait = 20;
    #[cfg(test)]
    {
        g.state.counter = 20;
    }
    let next = if screen == DemoScreen::Scores {
        MenuWait::ScoreDemo
    } else {
        MenuWait::KeyDemo
    };
    wait_for_menu_input(g, next, 11)
}

/// Continue polling or advance to the next attract screen when its wait expires.
pub(super) fn wait_for_start(g: &mut Game, wait: MenuWait) -> Phase {
    g.attract_wait -= 1;
    #[cfg(test)]
    {
        g.state.counter = g.attract_wait;
    }
    #[cfg(test)]
    g.nz(g.state.counter);
    if g.attract_wait != 0 {
        return wait_for_menu_input(g, wait, 14);
    }
    match wait {
        MenuWait::ScoreDemo => {
            at_site!(
                g,
                sites::WAIT_FOR_START_SITE_EMIT,
                g.emit(super::super::mode2::CLEAR_GRAPHICS)
            );
            traced!(sites::WAIT_FOR_START_TO_DRAW_TITLE, draw_title(g));
            #[cfg(test)]
            g.trace_call(KeyInstructions);
            g.cycles += 27;
            ShowBindings
        }
        MenuWait::KeyDemo => {
            g.cycles += 10;
            HighScores
        }
        MenuWait::Scores | MenuWait::Keys => {
            g.pending.demo = if matches!(wait, MenuWait::Scores) {
                DemoScreen::Scores
            } else {
                DemoScreen::Keys
            };
            #[cfg(test)]
            g.trace_call(g.pending.demo.resume());
            g.cycles += 13;
            Demo
        }
    }
}

/// Reuse level construction and spawn with a demo return point.
pub(super) fn demo(g: &mut Game) -> Phase {
    g.state.level = traced!(sites::DEMO_TO_RANDOM_BYTE, random_byte(g)) % super::LAYOUT_COUNT;
    g.state.layout = g.state.level;
    traced!(sites::DEMO_TO_DRAW_LEVEL, draw_level(g));
    let next = super::super::phase::SpawnDestination::Demo;
    g.pending.spawn = Some(next);
    #[cfg(test)]
    g.trace_call(next.resume());
    g.cycles += 29;
    Spawn
}

/// Prioritise starting a game over redefining keys.
pub(super) fn check_start(g: &mut Game) -> Phase {
    snapshot!(g, c = true);
    if !std::mem::take(&mut g.keyboard.pressed) {
        g.cycles += 5;
        return poll_key(g, FixedKey::Redefine, CheckRedefine);
    }
    g.attract_wait = 0;
    g.exit_attract_mode();
    g.transition(ChoosePlayers, 15)
}

/// Enter binding setup or begin the next delay.
pub(super) fn check_redefine(g: &mut Game) -> Phase {
    snapshot!(g, c = true);
    if !std::mem::take(&mut g.keyboard.pressed) {
        #[cfg(test)]
        g.nz(0);
        return g.transition(StartDelay, 10);
    }
    g.attract_wait = 0;
    g.exit_attract_mode();
    #[cfg(test)]
    g.trace_call(RestartTitle);
    g.cycles += 16;
    Redefine
}

/// Request the fixed start key.
pub(super) fn menu_input(g: &mut Game) -> Phase {
    #[cfg(test)]
    g.trace_call(StartDelay);
    g.cycles += 6;
    poll_key(g, FixedKey::Start, CheckStart)
}

/// Begin the simulated menu wait loop.
pub(super) const fn start_delay(g: &mut Game) -> Phase {
    snapshot!(g, x = 0, y = g.nz(0));
    g.cycles += 4;
    MenuDelay
}

/// Record the original menu return address for comparison.
#[cfg(test)]
fn wait_for_menu_input(g: &mut Game, screen: MenuWait, cycles: u64) -> Phase {
    g.trace_call(screen.into());
    queue_menu_wait(g, screen.into(), cycles)
}

#[cfg(not(test))]
use queue_menu_wait as wait_for_menu_input;

/// Save the screen continuation before polling.
const fn queue_menu_wait(
    g: &mut Game,
    #[cfg(test)] screen: Phase,
    #[cfg(not(test))] screen: MenuWait,
    cycles: u64,
) -> Phase {
    g.pending.menu = Some(screen);
    g.cycles += cycles;
    MenuInput
}

/// Advance whole delay iterations through the cycle budget and resume on completion.
pub(in crate::game) fn advance_delay(g: &mut Game, budget: u64) -> Phase {
    let (end, cost) = timing::menu_delay(u64::from(g.menu_ticks), budget);
    g.cycles += cost;
    #[cfg(test)]
    {
        let remaining = timing::DELAY_STEPS - end;
        g.x = remaining as u8;
        g.y = remaining.div_ceil(256) as u8;
        g.nz(if g.x == 0 { g.y } else { g.x });
    }
    if end < timing::DELAY_STEPS {
        g.menu_ticks = u16::try_from(end).unwrap();
        return MenuDelay;
    }
    g.menu_ticks = 0;
    let next = g.pending.menu.take().expect("menu wait");
    #[cfg(test)]
    return g.transition(next, 0);
    #[cfg(not(test))]
    next.into()
}
