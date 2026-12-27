use super::Action;
use super::DEATH_NOTES;
use super::Game;
use super::Note;
#[cfg(not(test))]
use super::Phase::{self, DeathSound, EndMovementSound, LoseLife, NextNote, UpdateActors};
#[cfg(test)]
use super::Phase::{self, *};
use super::requests::sound;

pub(super) fn pickup_note(kind: super::Pickup) -> Note {
    Note::immediate_noise(3, if kind == super::Pickup::Grain { 5 } else { 6 }, 4)
}

pub(super) const fn bonus_note() -> Note {
    Note::immediate_noise(1, 4, 1)
}

fn movement_note(action: Action, age: u8) -> Note {
    let pitch = match action {
        Action::Walk | Action::Ride => 100,
        Action::Climb => 150,
        Action::Jump if age < 11 => 150 + age * 2,
        Action::Jump | Action::Fall => {
            let base: u8 = if action == Action::Jump { 190 } else { 110 };
            // Pitch drops one extra step after the first wrap.
            base.wrapping_sub(age.wrapping_mul(2))
                .wrapping_sub(u8::from(age > base))
        }
    };
    Note::immediate_tone(1, pitch, 1)
}

pub(super) fn play_death_note(g: &mut Game, phase: Phase) -> Phase {
    let starting = phase == DeathSound;
    if starting {
        g.death_notes = &DEATH_NOTES;
        #[cfg(test)]
        {
            g.state.source = 0x2fb0u16.to_le_bytes();
            g.state.value = 0;
        }
    }
    #[cfg(test)]
    {
        g.state.counter = g.death_notes.len() as u8;
    }
    let Some((&[pitch, duration], remaining)) = g.death_notes.split_first() else {
        #[cfg(test)]
        g.nz(0);
        return g.transition(LoseLife, 13);
    };
    g.death_notes = remaining;
    g.cycles += if starting { 19 } else { 8 };
    #[cfg(test)]
    {
        g.state.death_note[4] = pitch;
        g.state.death_note[6] = duration;
        g.state.value += 2;
    }
    g.cycles += 28;
    sound(g, Note::queued_tone(2, pitch, duration), NextNote)
}

pub(super) fn movement_sound(g: &mut Game) -> Phase {
    snapshot!(g, a = g.nz((g.state.motion.dx | g.state.motion.dy) as u8));
    if g.state.motion.dx == 0 && g.state.motion.dy == 0 {
        return g.transition(UpdateActors, 14);
    }
    snapshot!(g, a = g.nz(g.state.schedule.tick() & 1));
    if !g.state.schedule.footstep_due() {
        return g.transition(UpdateActors, 22);
    }
    let age = g.state.motion.age;
    g.cycles += 17;
    let action = g.state.action();
    match action {
        Action::Walk => {
            g.cycles += 10;
        }
        Action::Climb => {
            g.cycles += 15;
            snapshot!(g, c = true);
        }
        Action::Jump if age < 11 => {
            g.cycles += 36;
            snapshot!(g, c = false);
        }
        Action::Jump | Action::Fall => {
            let jumping = g.state.action() == Action::Jump;
            g.cycles += if jumping { 35 } else { 33 };
            #[cfg(test)]
            let base: u8 = if jumping { 190 } else { 110 };
            snapshot!(
                g,
                c = u16::from(base.wrapping_sub(age)) >= u16::from(age) + u16::from(age > base)
            );
        }
        Action::Ride => {
            snapshot!(g, c = true, a = g.nz(g.state.motion.dx as u8));
            if g.state.motion.dx == 0 {
                return g.transition(UpdateActors, 32);
            }
            g.cycles += 29;
        }
    }
    let note = movement_note(action, age);
    g.cycles += 4;
    #[cfg(test)]
    {
        g.state.movement_note[4] = note.pitch;
    }
    sound(g, note, EndMovementSound)
}
