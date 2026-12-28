//! Host service adapters. A suspended game retains one request and its continuation until completion.

pub(super) use super::super::input::FixedKey;
use super::Game;
use super::Note;
#[cfg(not(test))]
use super::Phase::{self, Delay, KeyboardRequest, SystemRequest};
#[cfg(test)]
use super::Phase::{self, *};
use super::Request;

// A host request can pause the simulation until a later frame.
/// Install a nonempty request with no other operation pending and yield to its service phase.
pub(super) fn await_host(g: &mut Game, request: Request, next: Phase, cycles: u64) -> Phase {
    debug_assert!(g.pending.host.is_none());
    let phase = match request {
        Request::DelayFor(_) => Delay,
        Request::Key(_) | Request::Modifier(_) | Request::FirstKey | Request::KeyboardBarrier => {
            KeyboardRequest
        }
        Request::Sound(_) | Request::Name => SystemRequest,
        #[cfg(test)]
        Request::Clock | Request::SystemBarrier => SystemRequest,
        Request::None => unreachable!("idle host operation"),
    };
    #[cfg(test)]
    {
        g.request = request;
        g.pending.host = Some(next);
    }
    #[cfg(not(test))]
    {
        g.pending.host = Some((request, next));
    }
    #[cfg(test)]
    g.trace_call(next);
    g.cycles += cycles;
    phase
}

/// Suspend for a fixed key and resume at the supplied response check.
pub(super) fn poll_key(g: &mut Game, key: FixedKey, next: Phase) -> Phase {
    let operation = Request::Key(key as u8);
    snapshot!(g, x = !(key as u8), y = 255, a = g.nz(129));
    await_host(g, operation, next, 12)
}

/// Yield a note whose admission may stall on queue capacity.
pub(super) fn sound(g: &mut Game, note: Note, next: Phase) -> Phase {
    let operation = Request::Sound(note);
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
    await_host(g, operation, next, 12)
}

/// Request a game delay in original wait units, leaving conversion to the host.
pub(super) fn wait(g: &mut Game, units: u8, next: Phase) -> Phase {
    let operation = Request::DelayFor(units);
    snapshot!(g, a = g.nz(units));
    await_host(g, operation, next, 8)
}
