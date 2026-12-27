use super::Caption;
use super::Game;
use super::Phase::{self, *};
use super::Request;
use super::drawing::{KEY_PROMPTS, draw_caption, key_label, show_bindings};
use super::requests::{await_host, poll_key};

pub(super) const QUIT: u8 = 0x80;

pub(super) fn run_controls(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        ShowBindings | Redefine => {
            let show = phase == ShowBindings;
            draw_caption(
                g,
                #[cfg(test)]
                if show { 2974 } else { 2313 },
                if show {
                    Caption::Keys
                } else {
                    Caption::Selection
                },
            );
            g.request = Request::KeyTable;
            snapshot!(g, a = 172, x = 0, y = g.nz(255));
            await_host(
                g,
                KeyboardRequest,
                if show { ListBindings } else { BeginBinding },
                if show { 25 } else { 22 },
            )
        }
        ListBindings => {
            show_bindings(g);
            g.transition(KeyInstructions, 0)
        }
        BeginBinding => {
            #[cfg(test)]
            {
                g.state.source = 0x8000u16.to_le_bytes();
            }
            #[cfg(test)]
            {
                g.state.input = 0;
                g.state.score.digits[0] = 84;
            }
            draw_caption(
                g,
                #[cfg(test)]
                2341,
                KEY_PROMPTS[0].1,
            );
            g.cycles += 26;
            AskUp
        }
        AskUp => start_binding(g, 0),
        ScanShift | ScanControl => {
            g.request = Request::Modifier(u8::from(phase == ScanControl));
            snapshot!(
                g,
                a = 121,
                x = g.nz(if phase == ScanShift { 128 } else { 129 })
            );
            await_host(
                g,
                KeyboardRequest,
                if phase == ScanShift {
                    CheckShift
                } else {
                    CheckControl
                },
                10,
            )
        }
        CheckShift | CheckControl => {
            snapshot!(g, a = g.nz(g.x));
            if !std::mem::take(&mut g.key_pressed) {
                g.cycles += 5;
                return if phase == CheckShift {
                    ScanControl
                } else {
                    ScanKeyboard
                };
            }
            let code = u8::from(phase == CheckControl);
            g.scanned_key = Some(code);
            snapshot!(g, x = g.nz(code));
            g.cycles += 9;
            ValidateBinding
        }
        ScanKeyboard => {
            g.request = Request::FirstKey;
            snapshot!(g, a = g.nz(122));
            await_host(g, KeyboardRequest, CheckKeyboard, 8)
        }
        CheckKeyboard => {
            snapshot!(g, c = g.x == 255);
            let empty = g.scanned_key.is_none();
            g.cycles += 4 + u64::from(empty);
            if empty { ScanShift } else { ValidateBinding }
        }
        ValidateBinding => validate_binding(g),
        RejectBinding => {
            g.emit(
                #[cfg(test)]
                2512,
                7,
            );
            g.cycles += 11;
            ScanShift
        }
        PollResume => poll_key(g, 171, CheckResume),
        CheckPause | CheckResume | CheckQuit => {
            snapshot!(g, c = true);
            if !std::mem::take(&mut g.key_pressed) {
                g.cycles += 5;
                return if phase == CheckPause {
                    ReadControls
                } else {
                    PollWhilePaused
                };
            }
            g.cycles += 4;
            match phase {
                CheckPause => PollResume,
                CheckResume => poll_key(g, 143, CheckQuit),
                _ => {
                    snapshot!(g, a = g.nz(128));
                    g.state.input = QUIT;
                    g.transition(Move, 11)
                }
            }
        }
        PollWhilePaused => {
            g.pending.paused = true;
            #[cfg(test)]
            g.trace_call(CheckUnpause);
            g.cycles += 6;
            ReadControls
        }
        CheckUnpause => {
            g.cycles += 5;
            if g.state.input == 0 {
                g.cycles += 1;
                PollResume
            } else {
                ReadControls
            }
        }
        ReadControls => {
            g.state.input = 0;
            g.cycles += 10;
            poll_control(g)
        }
        ApplyBinding => {
            let index = g.pending.control_index;
            if std::mem::take(&mut g.key_pressed) {
                g.state.input |= 1 << index;
                snapshot!(g, a = g.state.input);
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
            if g.pending.control_index < g.state.bindings.len() {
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
        _ => unreachable!(),
    }
}

#[cfg(test)]
const CONTROL_RETURNS: [Phase; 5] = [ReadLeft, ReadDown, ReadUp, ReadJump, EndControls];

// Each keyboard response can end a host frame, including while paused.
fn poll_control(g: &mut Game) -> Phase {
    let index = g.pending.control_index;
    let binding = g.state.bindings[index];
    #[cfg(test)]
    {
        g.state.input_mask = 1 << index;
        g.x = g.nz(binding);
        g.trace_call(CONTROL_RETURNS[index]);
    }
    snapshot!(g, y = 255, a = g.nz(129));
    g.request = Request::Key(!binding);
    await_host(g, KeyboardRequest, ApplyBinding, 19)
}

#[cfg(test)]
const BINDING_RETURNS: [Phase; 5] = [SaveUp, SaveDown, SaveLeft, SaveRight, SaveJump];

fn start_binding(g: &mut Game, index: usize) -> Phase {
    g.pending.prompt_index = index;
    #[cfg(test)]
    g.trace_call(BINDING_RETURNS[index]);
    g.cycles += 6;
    ScanShift
}

// The reserved key is checked after the previously accepted bindings.
fn validate_binding(g: &mut Game) -> Phase {
    let code = g.scanned_key.take().expect("key selected for binding");
    let count = g.pending.prompt_index;
    #[cfg(test)]
    {
        g.state.index = code;
        g.state.value = !code;
        g.y = g.state.input;
        g.state.work.copy_from_slice(&[code & 15, code & 240, 0, 0]);
    }
    g.cycles += 35;
    let mut same_column = false;
    let mut same_row = false;
    let prior = KEY_PROMPTS[..count]
        .iter()
        .rev()
        .map(|&(slot, _)| !g.state.bindings[slot]);
    for (index, key) in prior.chain([84]).enumerate() {
        snapshot!(g, c = g.x >= key);
        g.cycles += 8 + u64::from(index != 0);
        if key == code {
            g.cycles += 1;
            return ScanShift;
        }
        let column = key & 15 == code & 15;
        let row = key >> 4 == code >> 4;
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
    if g.desktop_keyboard {
        same_column = false;
        #[cfg(test)]
        {
            g.state.work[2] = 0;
        }
    }
    if same_column && same_row {
        snapshot!(g, a = 214, x = 1, y = g.nz(0));
        return await_host(g, KeyboardRequest, RejectBinding, 22);
    }
    g.cycles += if same_column { 26 } else { 21 };
    #[cfg(test)]
    {
        g.state.input += 1;
        g.y = g.state.input;
        g.a = g.x;
        g.state.score.digits[usize::from(g.state.input)] = g.state.index;
    }
    key_label(g, code);
    #[cfg(test)]
    g.transition(BINDING_RETURNS[count], 0);

    g.state.bindings[KEY_PROMPTS[count].0] = !code;
    if let Some(&(_, caption)) = KEY_PROMPTS.get(count + 1) {
        draw_caption(
            g,
            #[cfg(test)]
            [2353, 2365, 2377, 2389][count],
            caption,
        );
        g.cycles += 13;
        return start_binding(g, count + 1);
    }
    g.pending.prompt_index = 0;
    g.keys_changed = true;
    g.transition(RestartTitle, 9)
}
