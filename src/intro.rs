use crate::{display::color, loader_logo, loader_text};

// Completed 50 Hz fields where the BBC beam first sees a VDU or palette change.
const FIELDS: &[u16] = &[
    0, 1, 2, 3, 18, 19, 34, 35, 40, 41, 50, 51, 52, 53, 54, 66, 67, 78, 79, 80, 81, 82, 83, 84,
    103, 113, 138, 148, 173, 183, 208, 218, 243, 253, 278, 288, 313, 323, 348, 358, 383, 393, 418,
    428, 453, 463, 488, 498, 506, 507, 508, 509, 515, 522, 523, 574, 575, 576, 578, 593, 594, 595,
    596, 611, 612, 613, 614, 615, 629, 630, 631, 632, 633, 672, 673, 674, 700, 701, 702, 703, 1172,
    1174, 1175, 1176, 1177, 1178, 1179, 1180, 1181, 1182, 1183, 1184, 1185, 1186, 1187, 1188, 1189,
    1190, 1191, 1192,
];

pub const FIELD_HZ: u32 = 50;
pub const LAST_FIELD: u16 = FIELDS[FIELDS.len() - 1];

pub struct Progress {
    pub changed: bool,
    pub complete: bool,
}

pub struct Intro {
    next: usize,
}
impl Intro {
    pub const fn new() -> Self {
        Self { next: 0 }
    }
    #[cfg(test)]
    pub fn skip(&mut self, pixels: &mut [u32]) {
        self.display(usize::from(LAST_FIELD), pixels);
    }
    pub fn pending(&self, field: usize) -> bool {
        FIELDS
            .get(self.next)
            .is_some_and(|&t| usize::from(t) <= field)
    }
    #[cfg(test)]
    pub fn display(&mut self, field: usize, pixels: &mut [u32]) -> bool {
        self.advance(field, pixels).complete
    }
    pub fn advance(&mut self, field: usize, pixels: &mut [u32]) -> Progress {
        let changed = self.pending(field);
        if changed {
            self.next = FIELDS.partition_point(|&t| usize::from(t) <= field);
            let t = usize::from(FIELDS[self.next - 1]);
            pixels.fill(color(0));
            match t {
                0..=77 => loader_text::boot(pixels, t),
                78..=80 => {
                    if t == 78 {
                        loader_text::boot(pixels, t);
                    }
                    loader_text::switch(pixels, t);
                }
                103..=498 if (t - 103) % 35 == 0 => (),
                81..=1171 => loader_logo::draw(pixels, t),
                _ => loader_text::instructions(pixels, t),
            }
        }
        Progress {
            changed,
            complete: self.next == FIELDS.len(),
        }
    }
}
#[test]
fn instruction_screen() {
    let mut pixels = vec![0; 640 * 512];
    assert!(Intro::new().display(1192, &mut pixels));
    for (i, &v) in include_bytes!("../tests/fixtures/loader.bin")
        .iter()
        .enumerate()
    {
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
    let mut records = include_bytes!("../assets/intro.bin")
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
