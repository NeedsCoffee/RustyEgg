//! Decimal scoring and the ranking editor. A qualifying row is inserted before the host supplies its name.

use super::super::ranking::{Award, DigitChange};
use super::Caption;
use super::Game;
#[cfg(not(test))]
use super::Phase::{self, CommitScore, CopyName, DisableEscape, FlushKeys, ReadName, ShowRanking};
#[cfg(test)]
use super::Phase::{self, *};
use super::Request;
use super::drawing::{draw_caption, show_player_number, xor_sprite};
use super::pixel_position;
use super::requests::await_host;
use super::select_sprite;
#[cfg(test)]
use super::trace_sites as sites;
use crate::game::state::SpriteColour;

// The first two digits of a player's eight-byte decimal score are hidden.
/// Apply a decimal award and request a life on the qualifying carry.
pub(super) fn add_score(g: &mut Game, award: Award) {
    g.state.colour = SpriteColour::MAGENTA;
    for change in g.state.score.award(award) {
        let earns_life = change.earns_life();
        let DigitChange {
            place,
            old,
            digit,
            carry,
        } = change;
        snapshot!(g, y = old);
        if earns_life {
            g.state.request_life();
        }
        snapshot!(g, c = carry, a = digit);
        g.cycles += super::timing::score_digit(earns_life, carry);
        #[cfg(test)]
        if carry {
            traced!(
                sites::ADD_SCORE_TO_SCORE_DIGIT,
                score_digit(g, place, old, digit)
            );
        } else {
            score_digit(g, place, old, digit);
        }
        #[cfg(not(test))]
        score_digit(g, place, old, digit);
        if carry {
            snapshot!(g, a = 1, x = g.nz(place.wrapping_sub(1)));
            g.cycles += if place == 0 { 12 } else { 7 };
        }
    }
}

/// Erase and redraw a changed score position.
fn score_digit(g: &mut Game, place: u8, old: u8, new: u8) {
    snapshot!(g, c = place >= 2);
    if place < 2 {
        #[cfg(test)]
        g.nz(place.wrapping_sub(2));
        g.cycles += 10;
        return;
    }
    let x = g.state.score_origin().wrapping_add(5 * (place + 1));
    #[cfg(test)]
    {
        g.state.work.copy_from_slice(&[x, new, place, old]);
    }
    #[cfg(test)]
    let mut calls = sites::SCORE_REDRAW.into_iter();
    for digit in [old, new] {
        #[cfg(test)]
        let call = calls.next().unwrap();
        snapshot!(g, x = x, y = 247, a = digit);
        traced!(call, draw_digit(g, x, 247, digit));
    }
    g.cycles += 57 + 7 * u64::from(place + 1);
    snapshot!(g, x = g.nz(place));
}

/// Draw a decimal image at game coordinates.
pub(super) fn draw_digit(g: &mut Game, x: u8, y: u8, digit: u8) {
    #[cfg(test)]
    g.push(digit);
    let position = traced!(sites::DRAW_DIGIT_TO_PIXEL_POSITION, pixel_position(g, x, y));
    #[cfg(test)]
    {
        g.pop();
        g.a = super::super::assets::SpriteId::digit(digit).code();
    }
    let image = traced!(
        sites::DRAW_DIGIT_TO_SELECT_SPRITE,
        select_sprite(g, super::super::assets::SpriteId::digit(digit))
    );
    traced!(
        sites::DRAW_DIGIT_TO_XOR_SPRITE,
        xor_sprite(g, position, image, g.state.colour)
    );
    g.cycles += 35;
}

// High scores consist of eight unpacked decimal digits and an eight-byte name.
#[cfg(test)]
pub(super) const SCORES: usize = 0x430;
/// Populate the initial table before saved scores are restored.
pub(super) fn seed_scores(g: &mut Game) {
    const STARTING_ROW: super::super::Ranking = super::super::Ranking {
        score: super::super::Score {
            digits: [0, 0, 0, 0, 1, 0, 0, 0],
        },
        name: *b"A&F     ",
    };
    g.state.rankings.fill(STARTING_ROW);
    snapshot!(g, x = 1);
    #[cfg(test)]
    g.invoke(10142, |g| trace_score_row(g, 1));
    g.cycles += 2630;
    #[cfg(test)]
    {
        g.state.counter = 0;
    }
    #[cfg(test)]
    g.nz(g.state.counter);
    snapshot!(g, a = 1, y = 4, c = true);
}

/// Convert row index to a VDU coordinate.
fn row_y(index: usize) -> u16 {
    704 - 48 * u16::try_from(index).unwrap()
}

/// Find the first strictly lower row so existing ties stay ahead.
pub(super) fn find_score(g: &mut Game) -> Option<usize> {
    g.cycles += 5;
    let score = g.state.score;
    for index in 0..g.state.rankings.len() {
        #[cfg(test)]
        let rank = u8::try_from(index).unwrap() + 1;
        #[cfg(test)]
        {
            g.state.counter = rank;
            g.x = rank;
            g.invoke(10195, |g| trace_score_row(g, rank));
        }
        let row = &g.state.rankings[index];
        let previous = &row.score.digits;
        let equal = score
            .digits
            .iter()
            .zip(previous)
            .take_while(|(a, b)| a == b)
            .count();
        let qualifies = score > row.score;
        g.cycles += super::timing::score_comparison(equal, qualifies);
        if qualifies {
            traced!(sites::FIND_SCORE_TO_INSERT_SCORE, insert_score(g, index));
            snapshot!(g, y = 7, a = 32, c = true);
            #[cfg(test)]
            g.nz(0);
            return Some(index);
        }
        snapshot!(g, y = equal as u8);
    }
    g.cycles += 5;
    #[cfg(test)]
    {
        g.state.counter = 11;
        g.a = 11;
        g.c = true;
        g.nz(0);
    }
    None
}

/// Shift lower rows down, discarding the former last entry.
fn insert_score(g: &mut Game, index: usize) {
    #[cfg(test)]
    let rank = u8::try_from(index).unwrap() + 1;
    // The displaced row aliases retired gameplay state only in the oracle.
    #[cfg(test)]
    if rank < 10 {
        let start = SCORES + index * 16;
        g.state[..].copy_within(start..start + 16, 48);
    }
    let rows = &mut g.state.rankings;
    let last = rows.len() - 1;
    rows.copy_within(index..last, index + 1);
    rows[index].score = g.state.score;
    rows[index].name.fill(b' ');
    #[cfg(test)]
    {
        g.state.work[0] = rank - 1;
        g.x = rank;
        g.invoke(10294, |g| trace_score_row(g, rank));
    }
    g.cycles += 77 + (last - index) as u64 * 611;
}

/// Render ranked scores with fixed-width names.
pub(super) fn show_scores(g: &mut Game) {
    #[cfg(test)]
    {
        g.state.counter = 1;
    }
    at_site!(
        g,
        sites::SHOW_SCORES_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::Scores)
    );
    #[cfg(test)]
    {
        g.state.score_line = row_y(0).to_le_bytes();
    }
    g.cycles += 27;
    for index in 0..g.state.rankings.len() {
        let rank = u8::try_from(index).unwrap() + 1;
        at_site!(
            g,
            sites::SHOW_SCORES_SITE_DRAW_CAPTION_2,
            draw_caption(g, Caption::ScoreLine(row_y(index)))
        );
        let tens = rank == 10;
        at_site!(
            g,
            sites::SHOW_SCORES_SITE_EMIT,
            g.emit(if tens { b'1' } else { b' ' })
        );
        at_site!(g, sites::SHOW_SCORES_SITE_EMIT_2, g.emit(b'0' + rank % 10));
        snapshot!(g, x = rank);
        #[cfg(test)]
        g.invoke(10355, |g| trace_score_row(g, rank));
        g.cycles += 48;
        let row = g.state.rankings[index];
        g.cycles += 55 + if tens { 7 } else { 1 };
        let mut printed = 0;
        for &digit in &row.score.digits {
            if digit == 0 {
                snapshot!(g, x = printed);
            }
            let blank = digit == 0 && printed == 0;
            if blank {
                snapshot!(g, a = 32);
                g.cycles += 17;
            } else {
                snapshot!(g, a = 48 + digit);
                printed += 1;
                g.cycles += if digit == 0 { 22 } else { 17 };
            }
            at_site!(
                g,
                sites::SHOW_SCORES_SITE_EMIT_3,
                g.emit(if blank { 32 } else { 48 + digit })
            );
            g.cycles += 13;
        }
        #[cfg(test)]
        {
            g.state.work[0] = printed;
        }
        g.cycles += 7;
        at_site!(g, sites::SHOW_SCORES_SITE_EMIT_4, g.emit(32));
        for &byte in &row.name {
            at_site!(g, sites::SHOW_SCORES_SITE_EMIT_5, g.emit(byte));
        }
        g.cycles += 155;
        #[cfg(test)]
        {
            g.state.counter += 1;
        }
        if index + 1 < g.state.rankings.len() {
            #[cfg(test)]
            {
                g.state.score_line = row_y(index + 1).to_le_bytes();
            }
            g.cycles += 25;
        }
    }
    g.cycles += 7;
    #[cfg(test)]
    {
        g.a = 11;
        g.y = 16;
        g.c = true;
        g.nz(0);
    }
}

/// Choose between returning immediately and prompting for a qualifying name.
pub(super) fn rank_score(g: &mut Game) -> Phase {
    let Some(index) = traced!(sites::RANK_SCORE_TO_FIND_SCORE, find_score(g)) else {
        return g.transition(ShowRanking, 19);
    };
    g.name_row = Some(index);
    #[cfg(test)]
    {
        g.state.index = index as u8 + 1;
    }
    let y = row_y(index);
    #[cfg(test)]
    {
        g.state.name_line = y.to_le_bytes();
    }
    at_site!(
        g,
        sites::RANK_SCORE_SITE_DRAW_CAPTION,
        draw_caption(g, Caption::EnterName)
    );
    at_site!(
        g,
        sites::RANK_SCORE_SITE_SHOW_PLAYER_NUMBER,
        show_player_number(g)
    );
    traced!(sites::RANK_SCORE_TO_SHOW_SCORES, show_scores(g));
    at_site!(
        g,
        sites::RANK_SCORE_SITE_DRAW_CAPTION_2,
        draw_caption(g, Caption::NameLine(y))
    );
    g.cycles += 78 + 27 * index as u64;
    snapshot!(g, a = 4, x = g.nz(1));
    await_host(g, super::Request::KeyboardBarrier, FlushKeys, 10)
}

/// Cross the keyboard flush boundary before editing.
pub(super) fn flush_keys(g: &mut Game) -> Phase {
    snapshot!(g, a = 15, x = g.nz(1));
    await_host(g, super::Request::KeyboardBarrier, DisableEscape, 10)
}

/// Prepare the name request after the Escape service.
pub(super) fn disable_escape(g: &mut Game) -> Phase {
    snapshot!(g, a = 229, x = 1, y = g.nz(0));
    await_host(g, super::Request::KeyboardBarrier, ReadName, 12)
}

/// Suspend until the session submits the editor contents.
pub(super) fn request_name(g: &mut Game) -> Phase {
    let operation = Request::Name;
    snapshot!(g, x = 157, y = 41, a = g.nz(0));
    await_host(g, operation, CopyName, 12)
}

/// Copy accepted bytes into the reserved row and continue to score commit.
pub(super) fn copy_name(g: &mut Game) -> Phase {
    let index = g.name_row.take().expect("qualified score");
    #[cfg(test)]
    let rank = u8::try_from(index).unwrap() + 1;
    snapshot!(g, x = rank);
    #[cfg(test)]
    g.invoke(10541, |g| trace_score_row(g, rank));
    #[cfg(not(test))]
    let name = &g.accepted_name;
    #[cfg(test)]
    let name = &g.state.entered_name[..super::super::NAME_BYTES];
    let len = name
        .iter()
        .position(|&byte| byte == b'\r')
        .unwrap_or(name.len());
    let row = &mut g.state.rankings[index];
    row.name[..len].copy_from_slice(&name[..len]);
    g.cycles += 59 + 21 * len as u64 + if len < super::super::NAME_BYTES { 9 } else { 0 }
        - u64::from(len == super::super::NAME_BYTES);
    #[cfg(test)]
    {
        g.a = name[len.min(7)];
        g.y = 8 + len as u8;
        g.c = true;
        g.nz(0);
    }
    CommitScore
}

/// Mirror reference addressing for a ranking row.
#[cfg(test)]
fn trace_score_row(g: &mut Game, rank: u8) {
    g.x = rank - 1;
    g.state.source = (0x430 + 16 * u16::from(rank - 1)).to_le_bytes();
    g.a = g.nz(g.state.source[1]);
    g.c = false;
}
