use super::Caption;
use super::Game;
use super::Phase::{self, *};
use super::Request;
use super::drawing::{draw_caption, show_player_number};
use super::pixel_position;
#[cfg(test)]
use super::players::trace_score_row;
use super::requests::await_host;
use super::select_sprite;
use super::sprite::xor_sprite;

// The first two digits of a player's eight-byte decimal score are hidden.
pub(super) fn add_score(g: &mut Game, mut place: u8, mut points: u8) {
    loop {
        let slot = usize::from(place);
        g.state.colour = 8;
        snapshot!(g, y = g.state.score[slot]);
        let old = g.state.score[slot];
        let sum = old.wrapping_add(points);
        if place == 3 {
            g.state.extra_life = g.state.extra_life.wrapping_add(1);
            g.cycles += 24;
        } else {
            g.cycles += 20;
        }
        snapshot!(g, c = sum >= 10, a = if g.c { sum - 10 } else { sum });
        let digit = if sum >= 10 { sum - 10 } else { sum };
        g.state.score[slot] = digit;
        if sum < 10 {
            g.cycles += 9;
            score_digit(g, place, old, digit);
            return;
        }
        g.cycles += 18;
        traced!(6863, score_digit(g, place, old, digit));
        points = 1;
        snapshot!(g, a = 1, x = g.nz(place.wrapping_sub(1)));
        let Some(previous) = place.checked_sub(1) else {
            g.cycles += 12;
            return;
        };
        place = previous;
        g.cycles += 7;
    }
}
fn score_digit(g: &mut Game, place: u8, old: u8, new: u8) {
    snapshot!(g, c = place >= 2);
    if place < 2 {
        #[cfg(test)]
        g.nz(place.wrapping_sub(2));
        g.cycles += 10;
        return;
    }
    let x = g.state.score_x.wrapping_add(5 * (place + 1));
    #[cfg(test)]
    {
        g.state.work.copy_from_slice(&[x, new, place, old]);
    }
    #[cfg(test)]
    let mut calls = [6900, 6909].into_iter();
    for digit in [old, new] {
        #[cfg(test)]
        let call = calls.next().unwrap();
        snapshot!(g, x = x, y = 247, a = digit);
        traced!(call, draw_digit(g, x, 247, digit));
    }
    g.cycles += 57 + 7 * u64::from(place + 1);
    snapshot!(g, x = g.nz(place));
}
pub(super) fn draw_digit(g: &mut Game, x: u8, y: u8, digit: u8) {
    #[cfg(test)]
    g.push(digit);
    let position = traced!(6916, pixel_position(g, x, y));
    #[cfg(test)]
    {
        g.pop();
        g.a = digit.wrapping_add(31);
    }
    let image = traced!(6923, select_sprite(g, digit.wrapping_add(31)));
    traced!(6926, xor_sprite(g, position, image));
    g.cycles += 35;
}

// High scores consist of eight unpacked decimal digits and an eight-byte name.
#[cfg(test)]
pub(super) const SCORES: usize = 0x430;
pub(super) fn seed_scores(g: &mut Game) {
    for entry in g.state.rankings.as_chunks_mut::<16>().0 {
        entry[..8].fill(0);
        entry[4] = 1;
        entry[8..].copy_from_slice(b"A&F     ");
    }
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
pub(super) fn find_score(g: &mut Game) -> Option<u8> {
    g.cycles += 5;
    let score = g.state.score;
    for index in 0..g.state.rankings.as_chunks::<16>().0.len() {
        let rank = index as u8 + 1;
        #[cfg(test)]
        {
            g.state.counter = rank;
            g.x = rank;
            g.invoke(10195, |g| trace_score_row(g, rank));
        }
        let row = &g.state.rankings.as_chunks::<16>().0[index];
        let previous = &row[..score.len()];
        let equal = score
            .iter()
            .zip(previous)
            .take_while(|(a, b)| a == b)
            .count();
        let qualifies = score.as_slice() > previous;
        g.cycles += super::timing::score_comparison(equal, qualifies);
        if qualifies {
            traced!(10223, insert_score(g, rank));
            snapshot!(g, y = 7, a = 32, c = true);
            #[cfg(test)]
            g.nz(0);
            return Some(rank);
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

fn insert_score(g: &mut Game, rank: u8) {
    let index = usize::from(rank - 1);
    // The displaced row aliases retired gameplay state only in the oracle.
    #[cfg(test)]
    if rank < 10 {
        let start = SCORES + index * 16;
        g.state.copy_within(start..start + 16, 48);
    }
    let rows = g.state.rankings.as_chunks_mut::<16>().0;
    let last = rows.len() - 1;
    rows.copy_within(index..last, index + 1);
    rows[index][..8].copy_from_slice(&g.state.score);
    rows[index][8..].fill(b' ');
    #[cfg(test)]
    {
        g.state.work[0] = rank - 1;
        g.x = rank;
        g.invoke(10294, |g| trace_score_row(g, rank));
    }
    g.cycles += 77 + (last - index) as u64 * 611;
}
pub(super) fn show_scores(g: &mut Game) {
    #[cfg(test)]
    {
        g.state.counter = 1;
    }
    draw_caption(
        g,
        #[cfg(test)]
        10306,
        Caption::Scores,
    );
    g.state.score_line = 704u16.to_le_bytes();
    g.cycles += 27;
    for rank in 1..=10 {
        draw_caption(
            g,
            #[cfg(test)]
            10323,
            Caption::ScoreLine,
        );
        let tens = rank == 10;
        g.emit(
            #[cfg(test)]
            10342,
            if tens { 49 } else { 32 },
        );
        g.emit(
            #[cfg(test)]
            10350,
            48 + rank % 10,
        );
        snapshot!(g, x = rank);
        #[cfg(test)]
        g.invoke(10355, |g| trace_score_row(g, rank));
        g.cycles += 48;
        let row = g.state.rankings.as_chunks::<16>().0[usize::from(rank - 1)];
        g.cycles += 55 + if tens { 7 } else { 1 };
        let mut printed = 0;
        for &digit in &row[..8] {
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
            g.emit(
                #[cfg(test)]
                10380,
                if blank { 32 } else { 48 + digit },
            );
            g.cycles += 13;
        }
        #[cfg(test)]
        {
            g.state.work[0] = printed;
        }
        g.cycles += 7;
        g.emit(
            #[cfg(test)]
            10390,
            32,
        );
        for &byte in &row[8..] {
            g.emit(
                #[cfg(test)]
                10395,
                byte,
            );
        }
        g.cycles += 155;
        #[cfg(test)]
        {
            g.state.counter += 1;
        }
        if rank != 10 {
            let next = 704 - u16::from(rank) * 48;
            g.state.score_line = next.to_le_bytes();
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

pub(super) fn score_entry(g: &mut Game, phase: Phase) -> Phase {
    match phase {
        RankScore => {
            let Some(rank) = traced!(10432, find_score(g)) else {
                return g.transition(ShowRanking, 19);
            };
            g.name_rank = rank;
            #[cfg(test)]
            {
                g.state.index = rank;
            }
            let y = 704 - 48 * u16::from(rank - 1);
            g.state.name_line = y.to_le_bytes();
            draw_caption(
                g,
                #[cfg(test)]
                10486,
                Caption::EnterName,
            );
            show_player_number(
                g,
                #[cfg(test)]
                10494,
            );
            traced!(10497, show_scores(g));
            draw_caption(
                g,
                #[cfg(test)]
                10504,
                Caption::NameLine,
            );
            g.cycles += 78 + 27 * u64::from(rank - 1);
            snapshot!(g, a = 4, x = g.nz(1));
            await_host(g, KeyboardRequest, FlushKeys, 10)
        }
        FlushKeys => {
            snapshot!(g, a = 15, x = g.nz(1));
            await_host(g, KeyboardRequest, DisableEscape, 10)
        }
        DisableEscape => {
            snapshot!(g, a = 229, x = 1, y = g.nz(0));
            await_host(g, KeyboardRequest, ReadName, 12)
        }
        ReadName => {
            g.request = Request::Name;
            snapshot!(g, x = 157, y = 41, a = g.nz(0));
            await_host(g, SystemRequest, CopyName, 12)
        }
        CopyName => {
            let rank = std::mem::take(&mut g.name_rank);
            snapshot!(g, x = rank);
            #[cfg(test)]
            g.invoke(10541, |g| trace_score_row(g, rank));
            let name = &g.state.entered_name[..8];
            let len = name
                .iter()
                .position(|&byte| byte == 13)
                .unwrap_or(name.len());
            let row = &mut g.state.rankings.as_chunks_mut::<16>().0[usize::from(rank - 1)];
            row[8..8 + len].copy_from_slice(&name[..len]);
            g.cycles += 59 + 21 * len as u64 + if len < 8 { 9 } else { 0 } - u64::from(len == 8);
            #[cfg(test)]
            {
                g.a = name[len.min(7)];
                g.y = 8 + len as u8;
                g.c = true;
                g.nz(0);
            }
            CommitScore
        }
        _ => unreachable!(),
    }
}
