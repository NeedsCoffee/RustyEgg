use super::Game;
use super::Note;
use super::Phase::{self, *};
use super::Request;

// A host request can pause the simulation until a later frame.
pub(super) fn await_host(g: &mut Game, request: Phase, next: Phase, cycles: u64) -> Phase {
    debug_assert!(g.pending.host.is_none());
    g.pending.host = Some(next);
    #[cfg(test)]
    g.trace_call(next);
    g.cycles += cycles;
    request
}

#[derive(Clone, Copy)]
#[repr(u8)]
pub(super) enum FixedKey {
    One = 0x30,
    Two = 0x31,
    Three = 0x11,
    Four = 0x12,
    Start = 0x51,
    Redefine = 0x46,
    Pause = 0x54,
    Escape = 0x70,
}

pub(super) fn poll_key(g: &mut Game, key: FixedKey, next: Phase) -> Phase {
    g.request = Request::Key(key as u8);
    snapshot!(g, x = !(key as u8), y = 255, a = g.nz(129));
    await_host(g, KeyboardRequest, next, 12)
}
pub(super) fn sound(g: &mut Game, note: Note, next: Phase) -> Phase {
    g.request = Request::Sound(note);
    snapshot!(
        g,
        x = match next {
            EndMovementSound => 152,
            NextNote => 160,
            _ => 176,
        },
        y = 12,
        a = g.nz(7)
    );
    await_host(g, SystemRequest, next, 12)
}
pub(super) fn wait(g: &mut Game, units: u8, next: Phase) -> Phase {
    g.request = Request::DelayFor(units);
    snapshot!(g, a = g.nz(units));
    await_host(g, Delay, next, 8)
}
