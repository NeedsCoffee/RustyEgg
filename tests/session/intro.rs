//! Check visible loader changes independently of the session poll clock.

use super::*;

#[test]
fn instruction_screen() {
    let mut pixels = vec![0; 640 * 512];
    assert!(Intro::new().display(1192, &mut pixels));
    for (i, &v) in include_bytes!("../fixtures/loader.bin").iter().enumerate() {
        assert_eq!(pixels[i], color(v.into()), "pixel {i}");
    }
}

#[test]
fn boot_text_has_left_margin() {
    let mut pixels = vec![0; 640 * 512];
    Intro::new().display(25, &mut pixels);
    let left = pixels
        .as_chunks::<640>()
        .0
        .iter()
        .filter_map(|row| row.iter().position(|&pixel| pixel != 0))
        .min();
    assert_eq!(left, Some(18), "first BBC glyph must be fully visible");
}

#[test]
fn centered_loader_graphics() {
    let mut pixels = vec![0; 640 * 512];
    let mut intro = Intro::new();
    for (field, margin) in [(100, 136), (703, 16), (1192, 8)] {
        intro.display(field, &mut pixels);
        let lit = pixels
            .iter()
            .enumerate()
            .filter(|(_, c)| **c != 0)
            .map(|(i, _)| i % 640);
        assert_eq!(lit.clone().min(), Some(margin), "field {field} left");
        assert_eq!(lit.max(), Some(639 - margin), "field {field} right");
    }
}

#[test]
fn skip_from_loading_or_logo_stays_on_instructions() {
    let mut expected = vec![0; 640 * 512];
    Intro::new().display(1192, &mut expected);
    for field in [0, 25, 100, 703, 1180] {
        let mut intro = Intro::new();
        let mut pixels = vec![0; 640 * 512];
        intro.display(field, &mut pixels);
        intro.skip(&mut pixels);
        assert!(intro.display(field + 1, &mut pixels));
        assert!(pixels == expected, "skip at field {field}");
    }
}

#[test]
fn every_loader_field_matches_recording() {
    let mut records = include_bytes!("../../assets/intro.bin")
        .as_chunks::<8>()
        .0
        .iter()
        .map(|r| {
            (
                u32::from_le_bytes(r[..4].try_into().unwrap()) as usize,
                u32::from_le_bytes(r[4..].try_into().unwrap()) as usize,
            )
        })
        .peekable();
    let mut actual = vec![0; 640 * 512];
    let mut expected = actual.clone();
    let mut intro = Intro::new();
    for field in 0..=1192 {
        let changed = records.peek().is_some_and(|&(t, _)| t == field);
        assert_eq!(intro.pending(field), changed, "change at {field}");
        if changed {
            let (_, count) = records.next().unwrap();
            for _ in 0..count {
                let (run, len) = records.next().unwrap();
                let start = run & 0xfffff;
                expected[start..start + len].fill(color((run >> 20) as u32));
            }
        }
        assert_eq!(intro.display(field, &mut actual), field == 1192);
        assert!(actual == expected, "loader field {field}");
    }
    assert!(records.next().is_none());
}
