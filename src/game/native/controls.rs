//! Binding prompts, pause and movement scans share a single pending keyboard response.

use super::super::input::MatrixKey;
use super::super::input::{Control, Modifier};
use super::Caption;
use super::Game;
#[cfg(not(test))]
use super::Phase::{
    self, ApplyBinding, AskUp, BeginBinding, CheckControl, CheckKeyboard, CheckQuit, CheckResume,
    CheckShift, CheckUnpause, KeyInstructions, ListBindings, Move, PollResume, PollWhilePaused,
    ReadControls, RejectBinding, RestartTitle, ScanControl, ScanKeyboard, ScanShift, ShowBindings,
    ValidateBinding,
};
#[cfg(test)]
use super::Phase::{self, *};
use super::Request;
use super::drawing::{KEY_PROMPTS, draw_caption, key_label, show_bindings};
use super::requests::{FixedKey, await_host, poll_key};
#[cfg(test)]
use super::trace_sites as sites;

use crate::game::input::Controls;

/// Select the key listing or interactive rebinding screen.
pub(super) fn display_bindings(g: &mut Game, phase: Phase) -> Phase {
    let show = phase == ShowBindings;
    at_site!(
        g,
        sites::KEY_CAPTION[usize::from(show)],
        draw_caption(
            g,
            if show {
                Caption::Keys
            } else {
                Caption::Selection
            }
        )
    );
    let operation = Request::KeyboardBarrier;
    snapshot!(g, a = 172, x = 0, y = g.nz(255));
    await_host(
        g,
        operation,
        if show { ListBindings } else { BeginBinding },
        if show { 25 } else { 22 },
    )
}

/// Render configured keys for the attract sequence.
pub(super) fn list_bindings(g: &mut Game) -> Phase {
    show_bindings(g);
    g.transition(KeyInstructions, 0)
}

/// Initialise the first key prompt.
pub(super) fn begin_binding(g: &mut Game) -> Phase {
    #[cfg(test)]
    {
        g.state.source = 0x8000u16.to_le_bytes();
    }
    #[cfg(test)]
    {
        g.state.input = Controls::default();
        g.state.score.digits[0] = RESERVED_H;
    }
    at_site!(
        g,
        sites::BEGIN_BINDING_SITE_DRAW_CAPTION,
        draw_caption(g, KEY_PROMPTS[0].1)
    );
    g.cycles += 26;
    AskUp
}

/// Request a separate Shift or Control reading.
pub(super) fn scan_modifier(g: &mut Game, modifier: Modifier) -> Phase {
    let operation = Request::Modifier(modifier as u8);
    snapshot!(
        g,
        a = 121,
        x = g.nz(if modifier == Modifier::Shift {
            128
        } else {
            129
        })
    );
    await_host(
        g,
        operation,
        if modifier == Modifier::Shift {
            CheckShift
        } else {
            CheckControl
        },
        10,
    )
}

/// Prefer held modifiers before ordinary matrix keys.
pub(super) fn check_modifier(g: &mut Game, modifier: Modifier) -> Phase {
    snapshot!(g, a = g.nz(g.x));
    if !std::mem::take(&mut g.keyboard.pressed) {
        g.cycles += 5;
        return if modifier == Modifier::Shift {
            ScanControl
        } else {
            ScanKeyboard
        };
    }
    let code = modifier as u8;
    g.keyboard.selected = Some(code);
    snapshot!(g, x = g.nz(code));
    g.cycles += 9;
    ValidateBinding
}

/// Request the first key in host scan order.
pub(super) fn scan_keyboard(g: &mut Game) -> Phase {
    let operation = Request::FirstKey;
    snapshot!(g, a = g.nz(122));
    await_host(g, operation, CheckKeyboard, 8)
}

/// Retry empty scans before validating a candidate.
pub(super) fn check_keyboard(g: &mut Game) -> Phase {
    snapshot!(g, c = g.x == 255);
    let empty = g.keyboard.selected.is_none();
    g.cycles += 4 + u64::from(empty);
    if empty { ScanShift } else { ValidateBinding }
}

/// Ring the display bell and restart the same prompt.
pub(super) fn reject_binding(g: &mut Game) -> Phase {
    at_site!(
        g,
        sites::REJECT_BINDING_SITE_EMIT,
        g.emit(super::super::mode2::BELL)
    );
    g.cycles += 11;
    ScanShift
}

/// Recheck the pause key before testing abort.
pub(super) fn poll_resume(g: &mut Game) -> Phase {
    poll_key(g, FixedKey::Pause, CheckResume)
}

/// Which keyboard response the pause loop is processing.
#[derive(PartialEq, Clone, Copy)]
pub(super) enum PauseCheck {
    Pause,
    Resume,
    Quit,
}

/// Branch to normal input, paused scanning or a latched quit action.
pub(super) fn check_pause_key(g: &mut Game, phase: PauseCheck) -> Phase {
    snapshot!(g, c = true);
    if !std::mem::take(&mut g.keyboard.pressed) {
        g.cycles += 5;
        return if phase == PauseCheck::Pause {
            ReadControls
        } else {
            PollWhilePaused
        };
    }
    g.cycles += 4;
    match phase {
        PauseCheck::Pause => PollResume,
        PauseCheck::Resume => poll_key(g, FixedKey::Escape, CheckQuit),
        PauseCheck::Quit => {
            snapshot!(g, a = g.nz(128));
            g.state.input = Controls::QUIT;
            g.transition(Move, 11)
        }
    }
}

/// Route the next completed scan to the unpause check.
pub(super) const fn poll_while_paused(g: &mut Game) -> Phase {
    g.pending.paused = true;
    ReadControls
}

/// Stay paused until a movement binding is active.
pub(super) fn check_unpause(g: &mut Game) -> Phase {
    g.cycles += 5;
    if g.state.input.idle() {
        g.cycles += 1;
        PollResume
    } else {
        ReadControls
    }
}

/// Clear the accumulated bitfield before scanning five controls.
pub(super) fn read_controls(g: &mut Game) -> Phase {
    g.state.input = Controls::default();
    g.cycles += 10;
    poll_control(g)
}

/// Merge the last response and advance the scan or resume movement.
pub(super) fn apply_binding(g: &mut Game) -> Phase {
    let index = g.pending.control_index;
    if std::mem::take(&mut g.keyboard.pressed) {
        g.state.input.press(Control::POLL[index]);
        snapshot!(g, a = g.state.input.raw());
        g.cycles += 13;
    } else {
        g.cycles += 5;
    }
    #[cfg(test)]
    {
        g.c = false;
        g.state.input_mask = g.nz(2 << index);
        g.transition(CONTROL_RETURNS[index], 0);
    }
    g.cycles += 11;
    g.pending.control_index += 1;
    if g.pending.control_index < Control::POLL.len() {
        return poll_control(g);
    }
    g.pending.control_index = 0;
    let next = if std::mem::take(&mut g.pending.paused) {
        CheckUnpause
    } else {
        Move
    };
    g.transition(next, 6)
}

#[cfg(test)]
const CONTROL_RETURNS: [Phase; 5] = [ReadLeft, ReadDown, ReadUp, ReadJump, EndControls];

// Each keyboard response can end a host frame, including while paused.
/// Request the control at the current polling index.
fn poll_control(g: &mut Game) -> Phase {
    let index = g.pending.control_index;
    let code = g.state.bindings.key(Control::POLL[index]);
    #[cfg(test)]
    {
        g.state.input_mask = 1 << index;
        g.x = g.nz(!code);
        g.trace_call(CONTROL_RETURNS[index]);
    }
    snapshot!(g, y = 255, a = g.nz(129));
    let operation = Request::Key(code);
    await_host(g, operation, ApplyBinding, 19)
}

#[cfg(test)]
const BINDING_RETURNS: [Phase; 5] = [SaveUp, SaveDown, SaveLeft, SaveRight, SaveJump];

/// Prepare a prompt and its test return point.
#[cfg(test)]
pub(super) fn start_binding(g: &mut Game, index: usize) -> Phase {
    g.trace_call(BINDING_RETURNS[index]);
    select_prompt(g, index)
}

#[cfg(not(test))]
pub(super) use select_prompt as start_binding;

/// Retain the prompt index across modifier scans.
pub(super) const fn select_prompt(g: &mut Game, index: usize) -> Phase {
    g.pending.prompt_index = index;
    g.cycles += 6;
    ScanShift
}

const RESERVED_H: u8 = FixedKey::Pause as u8;

// The reserved key is checked after the previously accepted bindings.
/// Reject duplicates and reserved H, applying matrix conflicts only in BBC mode.
pub(super) fn validate_binding(g: &mut Game) -> Phase {
    let code = g
        .keyboard
        .selected
        .take()
        .expect("key selected for binding");
    let count = g.pending.prompt_index;
    #[cfg(test)]
    {
        g.state.index = code;
        g.state.value = !code;
        g.y = g.state.input.raw();
        g.state.work.copy_from_slice(&[code & 15, code & 240, 0, 0]);
    }
    g.cycles += 35;
    let candidate = MatrixKey::from(code);
    let mut same_column = false;
    let mut same_row = false;
    let bindings = g.state.bindings;
    let prior = KEY_PROMPTS[..count]
        .iter()
        .rev()
        .map(|&(slot, _)| bindings.key(slot));
    for (index, key) in prior.chain([RESERVED_H]).enumerate() {
        snapshot!(g, c = g.x >= key);
        g.cycles += 8 + u64::from(index != 0);
        if key == code {
            g.cycles += 1;
            return ScanShift;
        }
        let existing = MatrixKey::from(key);
        let column = existing.column == candidate.column;
        let row = existing.row == candidate.row;
        same_column |= column;
        same_row |= row;
        g.cycles += 28 + 4 * (u64::from(column) + u64::from(row));
        #[cfg(test)]
        {
            g.c = (key & 240) >= g.state.work[1];
            g.state.work[2] += u8::from(column);
            g.state.work[3] += u8::from(row);
            g.y = g.y.wrapping_sub(1);
        }
    }
    // Only the BBC keyboard matrix rejects a key sharing both a row and a column.
    let column_conflict = same_column && !g.desktop_keyboard;
    #[cfg(test)]
    if g.desktop_keyboard {
        g.state.work[2] = 0;
    }
    if column_conflict && same_row {
        snapshot!(g, a = 214, x = 1, y = g.nz(0));
        return await_host(g, super::Request::KeyboardBarrier, RejectBinding, 22);
    }
    g.cycles += if column_conflict { 26 } else { 21 };
    #[cfg(test)]
    {
        g.state.input.advance_prompt();
        g.y = g.state.input.raw();
        g.a = g.x;
        g.state.score.digits[usize::from(g.state.input.raw())] = g.state.index;
    }
    key_label(g, code);
    #[cfg(test)]
    g.transition(BINDING_RETURNS[count], 0);

    g.state.bindings.assign(KEY_PROMPTS[count].0, code);
    if let Some(&(_, caption)) = KEY_PROMPTS.get(count + 1) {
        at_site!(g, sites::BIND_PROMPT[count], draw_caption(g, caption));
        g.cycles += 13;
        return start_binding(g, count + 1);
    }
    g.pending.prompt_index = 0;
    g.pending_saves.keys = true;
    g.transition(RestartTitle, 9)
}
