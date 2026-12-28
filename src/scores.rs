//! Shared score file codec. Native and browser storage must preserve the same ranking and name limits.

#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use rustyegg::game::Game;
use rustyegg::game::HighScores;
#[cfg(all(test, not(any(native_windows, target_arch = "wasm32"))))]
use std::fs;
use std::io;
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
use std::path::Path;

/// Require ten consecutive ranks in descending or tied order with printable names.
pub fn parse(text: &str) -> Option<HighScores> {
    let mut lines = text.lines();
    if lines.next()? != "[HighScores]" {
        return None;
    }
    let mut scores = HighScores::default();
    let mut previous = None;
    for (index, row) in scores.iter_mut().enumerate() {
        let (rank, entry) = lines.next()?.split_once('=')?;
        let (digits, name) = entry.split_once(',')?;
        if rank.parse::<usize>().ok()? != index + 1
            || digits.len() != row.score.digits.len()
            || !digits.bytes().all(|c| c.is_ascii_digit())
            || previous.is_some_and(|prior| digits > prior)
            || name.len() > row.name.len()
            || !name.bytes().all(|c| (32..127).contains(&c))
        {
            return None;
        }
        previous = Some(digits);
        for (dst, digit) in row.score.digits.iter_mut().zip(digits.bytes()) {
            *dst = digit - b'0';
        }
        row.name.fill(b' ');
        row.name[..name.len()].copy_from_slice(name.as_bytes());
    }
    lines.next().is_none().then_some(scores)
}

/// Stage a valid score file for boot, accepting a missing file.
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
pub fn load(path: &Path, game: &mut Game) -> io::Result<()> {
    let Some(text) = crate::storage::read_optional(path)? else {
        return Ok(());
    };
    let scores = parse(&text)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid high-score table"))?;
    game.restore_scores_on_boot(scores);
    Ok(())
}

/// Serialise fixed-width decimal scores with their player names.
pub fn encode(scores: &HighScores) -> io::Result<String> {
    let mut text = String::from("[HighScores]\n");
    for (index, row) in scores.iter().enumerate() {
        text.push_str(&(index + 1).to_string());
        text.push('=');
        text.extend(row.score.digits.iter().map(|d| char::from(b'0' + d)));
        text.push(',');
        let name = std::str::from_utf8(&row.name)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?
            .trim_end();
        text.push_str(name);
        text.push('\n');
    }
    Ok(text)
}

/// Encode the full table before replacing its file.
#[cfg(not(any(native_windows, target_arch = "wasm32")))]
pub fn save(path: &Path, scores: &HighScores) -> io::Result<()> {
    crate::storage::save(path, encode(scores)?)
}

#[cfg(not(native_windows))]
#[test]
fn score_survives_restart() {
    let path = std::env::temp_dir().join(format!(
        "rustyegg-test-{}-{}.ini",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let mut game = Game::desktop();
    load(&path, &mut game).unwrap();
    for i in 0..500 {
        game.keys = if i < 20 { vec![0x51] } else { vec![0x30] };
        game.step();
        if game.ticks != 0 {
            break;
        }
    }
    game.keys.clear();
    game.set_player_lives(1);
    game.set_player_score(rustyegg::game::Score {
        digits: [9, 0, 0, 0, 0, 0, 0, 0],
    });
    game.kill_player();
    for _ in 0..500 {
        game.step();
        if game.entering_name() {
            break;
        }
    }
    assert!(game.entering_name());
    assert!(game.take_completed_scores().is_none());
    game.name = Some("NICK,A&F".into());
    game.step();
    let table = *game.take_completed_scores().unwrap();
    assert_eq!(&table[0].name, b"NICK,A&F");
    assert!(game.take_completed_scores().is_none());
    save(&path, &table).unwrap();
    save(&path, &table).unwrap();
    let mut restarted = Game::desktop();
    load(&path, &mut restarted).unwrap();
    fs::remove_file(path).unwrap();
    restarted.step();
    assert_eq!(restarted.rankings(), &table);
    let mut fresh = Game::desktop();
    fresh.step();
    assert_ne!(fresh.screen(), restarted.screen());
}
