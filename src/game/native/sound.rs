use super::Action;
use super::DEATH_NOTES;
use super::Game;
use super::Note;
use super::Phase::{self, *};
use super::requests::sound;

pub(super) fn run_sound(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        DeathSound | NextNote => {
            if phase == DeathSound {
                #[cfg(test)]
                {
                    g.state.source = 0x2fb0u16.to_le_bytes();
                    g.state.value = 0;
                }
                g.death_remaining = DEATH_NOTES.len() as u8;
                #[cfg(test)]
                {
                    g.state.counter = g.death_remaining;
                }
                g.cycles += 19;
            } else {
                g.death_remaining -= 1;
                #[cfg(test)]
                {
                    g.state.counter = g.death_remaining;
                }
                if g.death_remaining == 0 {
                    #[cfg(test)]
                    g.nz(0);
                    return g.transition(LoseLife, 13);
                }
                g.cycles += 8;
            }
            let [pitch, duration] = DEATH_NOTES[DEATH_NOTES.len() - usize::from(g.death_remaining)];
            #[cfg(test)]
            {
                g.state.death_note[4] = pitch;
                g.state.death_note[6] = duration;
                g.state.value += 2;
            }
            g.cycles += 28;
            sound(
                g,
                Note {
                    channel: 3,
                    envelope: 2,
                    pitch,
                    duration,
                },
                NextNote,
            )
        }
        _ => unreachable!(),
    }
}

pub(super) fn movement_sound(g: &mut Game) -> Phase {
    snapshot!(g, a = g.nz((g.state.dx | g.state.dy) as u8));
    if g.state.dx == 0 && g.state.dy == 0 {
        return g.transition(UpdateActors, 14);
    }
    snapshot!(g, a = g.nz(g.state.update_slot & 1));
    if g.state.update_slot & 1 != 0 {
        return g.transition(UpdateActors, 22);
    }
    let age = g.state.age;
    g.cycles += 17;
    let pitch = match g.state.action() {
        Action::Walk => {
            g.cycles += 10;
            100
        }
        Action::Climb => {
            g.cycles += 15;
            snapshot!(g, c = true);
            150
        }
        Action::Jump if age < 11 => {
            g.cycles += 36;
            snapshot!(g, c = false);
            150 + age * 2
        }
        Action::Jump | Action::Fall => {
            let jumping = g.state.action() == Action::Jump;
            g.cycles += if jumping { 35 } else { 33 };
            let base: u8 = if jumping { 190 } else { 110 };
            // The original pitch drops an extra step after the first wrap.
            let drop = age.wrapping_mul(2).wrapping_add(u8::from(age > base));
            snapshot!(
                g,
                c = u16::from(base.wrapping_sub(age)) >= u16::from(age) + u16::from(age > base)
            );
            base.wrapping_sub(drop)
        }
        Action::Ride => {
            snapshot!(g, c = true, a = g.nz(g.state.dx as u8));
            if g.state.dx == 0 {
                return g.transition(UpdateActors, 32);
            }
            g.cycles += 29;
            100
        }
    };
    g.cycles += 4;
    #[cfg(test)]
    {
        g.state.movement_note[4] = pitch;
    }
    sound(
        g,
        Note {
            channel: 19,
            envelope: 1,
            pitch,
            duration: 1,
        },
        EndMovementSound,
    )
}
