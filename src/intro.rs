// The BASIC loader runs before CH_EGG. Each recorded field contains
// (start pixel | physical colour << 20, run length) pairs.
pub struct Intro {
    data: &'static [u8],
}
fn word(bytes: &[u8]) -> usize {
    u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize
}
fn rgb(v: usize) -> u32 {
    let v = v as u32;
    ((v & 1) << 16 | (v & 2) << 7 | (v & 4) >> 2) * 255
}
impl Intro {
    pub fn new() -> Self {
        Self {
            data: include_bytes!("../assets/intro.bin"),
        }
    }
    pub fn skip(&mut self, pixels: &mut [u32]) {
        // Fields are deltas, so apply every remaining change before showing instructions.
        self.display(usize::MAX, pixels);
    }
    pub fn display(&mut self, field: usize, pixels: &mut [u32]) -> bool {
        while !self.data.is_empty() && word(self.data) <= field {
            let runs = word(&self.data[4..]);
            self.data = &self.data[8..];
            for _ in 0..runs {
                let run = word(self.data);
                let start = run & 0xfffff;
                let len = word(&self.data[4..]);
                pixels[start..start + len].fill(rgb(run >> 20));
                self.data = &self.data[8..];
            }
        }
        self.data.is_empty()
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
        assert_eq!(pixels[i], rgb(v.into()), "pixel {i}");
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
