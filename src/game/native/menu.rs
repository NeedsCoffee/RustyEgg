use super::Caption;
use super::Game;
use super::PALETTE;
use super::Phase::{self, *};
use super::drawing::draw_caption;
use super::players::random_byte;
use super::requests::{await_host, poll_key, wait};
use super::scores::{seed_scores, show_scores};
use super::stages::{draw_level, draw_title, initialise_players, instructions, title_screen};

// Boot, player selection and attract-mode screens. OS key scans may
// yield to the host, so resume at the exact poll following each wait.
pub(super) fn menu(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        Boot => {
            #[cfg(test)]
            g.trace_call(Attract);
            g.cycles += 6;
            snapshot!(g, a = 140, x = 12, y = g.nz(0));
            await_host(g, KeyboardRequest, Configured, 12)
        }
        Initialise => {
            #[cfg(test)]
            let mut calls = [11033, 11038, 11043, 11048].into_iter();
            for byte in [22, 2, 5, 5] {
                #[cfg(test)]
                let call = calls.next().unwrap();
                g.emit(
                    #[cfg(test)]
                    call,
                    byte,
                );
            }
            g.state.bindings.copy_from_slice(&[152, 153, 158, 190, 157]);
            traced!(11071, seed_scores(g));
            g.cycles += 63;
            FirstEnvelope
        }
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
        SetPalette => {
            for i in (0..16).rev() {
                g.state.palette = [i as u8, PALETTE[i]];
                draw_caption(
                    g,
                    #[cfg(test)]
                    11120,
                    Caption::Palette,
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
        ChoosePlayers => {
            #[cfg(test)]
            g.trace_call(AnnouncePlayer);
            g.cycles += 6;
            draw_caption(
                g,
                #[cfg(test)]
                11155,
                Caption::PlayerCount,
            );
            g.cycles += 10;
            StartTimeout
        }
        StartTimeout => {
            g.player_polls = 25600;
            #[cfg(test)]
            {
                g.state.work[0] = 0;
                g.state.work[1] = 100;
            }
            g.cycles += 10;
            PollPlayers
        }
        PollPlayers => poll_key(g, 207, OnePlayer),
        OnePlayer | TwoPlayers | ThreePlayers | FourPlayers => {
            snapshot!(g, c = true);
            let (number, following) = match phase {
                OnePlayer => (1, Some((206, TwoPlayers))),
                TwoPlayers => (2, Some((238, ThreePlayers))),
                ThreePlayers => (3, Some((237, FourPlayers))),
                _ => (4, None),
            };
            if std::mem::take(&mut g.key_pressed) {
                g.player_polls = 0;
                g.state.player_count = number;
                g.state.active_players = number;
                snapshot!(g, c = false, a = g.nz(48 + number));
                g.emit(
                    #[cfg(test)]
                    11258,
                    48 + number,
                );
                g.cycles += 25;
                return wait(g, 5, StartPlayers);
            }
            g.cycles += 5;
            if let Some((key, next)) = following {
                return poll_key(g, key, next);
            }
            g.player_polls -= 1;
            g.cycles += if g.player_polls.is_multiple_of(256) {
                14
            } else {
                7
            };
            #[cfg(test)]
            {
                g.state.work[0] = g.player_polls as u8;
                g.state.work[1] = g.player_polls.div_ceil(256) as u8;
            }
            if g.player_polls != 0 {
                g.cycles += 1;
                return PollPlayers;
            }
            let _discarded = g.transition(AnnouncePlayer, 0);
            #[cfg(test)]
            let high = ((_discarded.address() - 1) >> 8) as u8;
            snapshot!(g, a = g.nz(high));
            g.cycles += 11;
            Attract
        }
        StartPlayers => {
            initialise_players(g);
            g.transition(AnnouncePlayer, 0)
        }
        Attract => {
            #[cfg(test)]
            g.trace_call(ChoosePlayers);
            g.cycles += 6;
            #[cfg(test)]
            {
                g.state.menu_depth = g.sp;
            }
            traced!(11380, title_screen(g));
            g.cycles += 11;
            HighScores
        }
        HighScores => {
            g.emit(
                #[cfg(test)]
                11385,
                16,
            );
            traced!(11388, draw_title(g));
            traced!(11391, show_scores(g));
            g.cycles += 20;
            ScoreInstructions
        }
        ScoreInstructions | KeyInstructions => {
            traced!(
                if phase == ScoreInstructions {
                    11394
                } else {
                    11433
                },
                instructions(g)
            );
            snapshot!(g, a = g.nz(30));
            g.attract_wait = 30;
            #[cfg(test)]
            {
                g.state.counter = 30;
            }
            let next = if phase == ScoreInstructions {
                ScoreWait
            } else {
                KeyWait
            };
            wait_for_menu_input(g, next, 17)
        }
        ScoreDemo | KeyDemo => {
            snapshot!(g, a = g.nz(20));
            g.attract_wait = 20;
            #[cfg(test)]
            {
                g.state.counter = 20;
            }
            let next = if phase == ScoreDemo {
                ScoreDemoWait
            } else {
                KeyDemoWait
            };
            wait_for_menu_input(g, next, 11)
        }
        ScoreWait | ScoreDemoWait | KeyWait | KeyDemoWait => {
            g.attract_wait -= 1;
            #[cfg(test)]
            {
                g.state.counter = g.attract_wait;
            }
            #[cfg(test)]
            g.nz(g.state.counter);
            if g.attract_wait != 0 {
                return wait_for_menu_input(g, phase, 14);
            }
            match phase {
                ScoreDemoWait => {
                    g.emit(
                        #[cfg(test)]
                        11424,
                        16,
                    );
                    traced!(11427, draw_title(g));
                    #[cfg(test)]
                    g.trace_call(KeyInstructions);
                    g.cycles += 27;
                    ShowBindings
                }
                KeyDemoWait => {
                    g.cycles += 10;
                    HighScores
                }
                _ => {
                    let next = if phase == ScoreWait {
                        ScoreDemo
                    } else {
                        KeyDemo
                    };
                    g.pending.demo = Some(next);
                    #[cfg(test)]
                    g.trace_call(next);
                    g.cycles += 13;
                    Demo
                }
            }
        }
        Demo => {
            traced!(11464, random_byte(g));
            g.state.level = g.state.seed[0] & 7;
            g.state.layout = g.state.level;
            traced!(11475, draw_level(g));
            let next = EndDemo;
            g.pending.spawn = Some(next);
            #[cfg(test)]
            g.trace_call(next);
            g.cycles += 29;
            Spawn
        }
        CheckStart => {
            snapshot!(g, c = true);
            if !std::mem::take(&mut g.key_pressed) {
                g.cycles += 5;
                return poll_key(g, 185, CheckRedefine);
            }
            g.attract_wait = 0;
            g.exit_attract_mode();
            g.transition(ChoosePlayers, 15)
        }
        CheckRedefine => {
            snapshot!(g, c = true);
            if !std::mem::take(&mut g.key_pressed) {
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
        RestartTitle => {
            g.cycles += 3;
            HighScores
        }
        MenuInput => {
            #[cfg(test)]
            g.trace_call(StartDelay);
            g.cycles += 6;
            poll_key(g, 174, CheckStart)
        }
        StartDelay => {
            snapshot!(g, x = 0, y = g.nz(0));
            g.cycles += 4;
            MenuDelay
        }
        _ => unreachable!(),
    }
}

fn wait_for_menu_input(g: &mut Game, screen: Phase, cycles: u64) -> Phase {
    g.pending.menu = Some(screen);
    #[cfg(test)]
    g.trace_call(screen);
    g.cycles += cycles;
    MenuInput
}

// Each group takes 255 short steps and one longer step. Stop at the first
// completed step on or past the frame budget, including the final return.
const DELAY_STEPS: u64 = 65_536;
const GROUP: u64 = 256;
const STEP_COST: u64 = 5;
const GROUP_COST: u64 = GROUP * STEP_COST + 4;

fn delay_cost(steps: u64) -> u64 {
    steps * STEP_COST + 4 * (steps / GROUP) + 5 * u64::from(steps == DELAY_STEPS)
}

pub(in crate::game) fn advance_delay(g: &mut Game, budget: u64) -> Phase {
    let start = u64::from(g.menu_ticks);
    let spent = delay_cost(start);
    let target = spent + budget.max(1);
    let groups = (target - 1) / GROUP_COST;
    let partial = (target - groups * GROUP_COST)
        .div_ceil(STEP_COST)
        .min(GROUP);
    let end = (groups * GROUP + partial).min(DELAY_STEPS);
    g.cycles += delay_cost(end) - spent;
    g.menu_ticks = end as u16;
    #[cfg(test)]
    {
        let remaining = DELAY_STEPS - end;
        g.x = remaining as u8;
        g.y = remaining.div_ceil(GROUP) as u8;
        g.nz(if g.x == 0 { g.y } else { g.x });
    }
    if end < DELAY_STEPS {
        return MenuDelay;
    }
    let next = g.pending.menu.take().expect("menu wait");
    g.transition(next, 0)
}
