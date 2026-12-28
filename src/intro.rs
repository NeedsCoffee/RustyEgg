//! Opening sequence indexed by completed 50 Hz video fields. Only fields with visible changes require drawing.

use crate::display::color;

pub(crate) mod audio;
mod logo;
mod text;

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

/// Separate redraw demand from permission to leave the loader.
pub struct Progress {
    pub changed: bool,
    pub complete: bool,
}

/// Cursor into the sparse field schedule.
pub struct Intro {
    next: usize,
}
impl Intro {
    /// Begin before the first visible change.
    pub const fn new() -> Self {
        Self { next: 0 }
    }

    /// Jump to the final instruction image in tests.
    #[cfg(test)]
    pub fn skip(&mut self, pixels: &mut [u32]) {
        self.display(usize::from(LAST_FIELD), pixels);
    }

    /// Whether at least one undrawn change is now due.
    pub fn pending(&self, field: usize) -> bool {
        FIELDS
            .get(self.next)
            .is_some_and(|&t| usize::from(t) <= field)
    }

    /// Advance a test image and return completion.
    #[cfg(test)]
    pub fn display(&mut self, field: usize, pixels: &mut [u32]) -> bool {
        self.advance(field, pixels).complete
    }

    /// Render the latest due field into the full session buffer, skipping obsolete changes.
    pub fn advance(&mut self, field: usize, pixels: &mut [u32]) -> Progress {
        let changed = self.pending(field);
        if changed {
            self.next = FIELDS.partition_point(|&t| usize::from(t) <= field);
            let t = usize::from(FIELDS[self.next - 1]);
            pixels.fill(color(0));
            match t {
                0..=77 => text::boot(pixels, t),
                78..=80 => {
                    if t == 78 {
                        text::boot(pixels, t);
                    }
                    text::switch(pixels, t);
                }
                103..=498 if (t - 103) % 35 == 0 => (),
                81..=1171 => logo::draw(pixels, t),
                _ => text::instructions(pixels, t),
            }
        }
        Progress {
            changed,
            complete: self.next == FIELDS.len(),
        }
    }
}

#[cfg(test)]
#[path = "../tests/session/intro.rs"]
mod tests;
