//! Rasterise the opening graphics using build-time ring vertices and field-specific visibility limits.

use crate::display::color;

type Point = (i32, i32);
/// One timed triangular ray and its initial clipping limit.
struct Ray {
    field: usize,
    clip: i32,
    triangle: (i32, i32, i32, i32),
}

/// Intermediate indexed drawing surface before palette expansion.
struct Canvas {
    ink: Vec<u8>,
}
impl Canvas {
    /// Convert graphics coordinates to raster positions.
    const fn project(x: i32, y: i32) -> Point {
        (81 + x.div_euclid(8), 131 - y.div_euclid(4))
    }

    /// Paint a horizontal interval in one colour.
    fn span(&mut self, y: i32, left: i32, right: i32, c: u8) {
        self.ink
            [usize::try_from(y * 160 + left).unwrap()..=usize::try_from(y * 160 + right).unwrap()]
            .fill(c);
    }

    /// Draw a filled triangle over the available scanlines.
    fn triangle(&mut self, a: Point, b: Point, c: Point, ink: u8) {
        self.clipped_triangle(a, b, c, ink, 0..256);
    }

    /// Walk edges and fill only lines already visible to the beam.
    fn clipped_triangle(
        &mut self,
        a: Point,
        b: Point,
        c: Point,
        ink: u8,
        lines: std::ops::Range<i32>,
    ) {
        let mut edges = [(160, -1); 256];
        for (mut start, mut end) in [(a, b), (b, c), (c, a)] {
            if start.1 > end.1 {
                std::mem::swap(&mut start, &mut end);
            }
            let dx = (end.0 - start.0).abs();
            let dy = end.1 - start.1;
            let steps = if dy == 0 { dx.max(1) } else { dy };
            for step in 0..=steps {
                let column =
                    start.0 + (end.0 - start.0).signum() * ((step * dx + steps / 2) / steps);
                let y = start.1 + (step * dy + steps / 2) / steps;
                let edge = &mut edges[usize::try_from(y).unwrap()];
                edge.0 = edge.0.min(column);
                edge.1 = edge.1.max(column);
            }
        }
        for (y, (left, right)) in (0..).zip(edges) {
            if right >= left && lines.contains(&y) {
                self.span(y, left, right, ink);
            }
        }
    }

    /// Clip glyph rows independently to reproduce partial field updates.
    fn text(&mut self, x: i32, y: i32, s: &[u8], c: u8, clip: [i32; 7]) {
        for (i, &ch) in s.iter().enumerate() {
            let start = (ch as usize - 32) * 8;
            for (row, &limit) in clip.iter().enumerate() {
                let bits = include_bytes!("../../assets/font.bin")[start + row];
                for j in 0..8 {
                    let col = x + i32::try_from(i).unwrap() * 8 + j;
                    if col < limit && bits & (128 >> j) != 0 {
                        self.ink[(usize::try_from(y).unwrap() + row) * 160
                            + usize::try_from(col).unwrap()] = c;
                    }
                }
            }
        }
    }

    /// Join successive precomputed ring vertices into filled strips.
    fn logo(&mut self) {
        let vertices = include_bytes!(concat!(env!("OUT_DIR"), "/logo.bin"))
            .as_chunks::<2>()
            .0;
        let vertex = |[x, y]: [u8; 2]| (i32::from(x), i32::from(y));
        let (inner, rings) = vertices.split_at(16);
        let [small, middle, outer, ..] = rings.as_chunks::<25>().0 else {
            unreachable!()
        };
        // Each generated ring includes one extra endpoint for the strips.
        for (fan, ink) in [(&outer[..24], 4), (&inner[..15], 3)] {
            for pair in fan.iter().zip(fan.iter().cycle().skip(1)) {
                self.triangle(Self::project(0, 0), vertex(*pair.0), vertex(*pair.1), ink);
            }
        }
        for ring in [small, middle, outer] {
            let mut a = vertex(ring[24]);
            let mut b = vertex(ring[0]);
            for c in ring[..24].iter().copied().cycle().take(26).map(vertex) {
                self.triangle(a, b, c, 3);
                a = b;
                b = c;
            }
        }
        for (x, ch) in [(-188, b'A'), (-104, b'F'), (48, b'A'), (128, b'F')] {
            let (x, y) = Self::project(x, 16);
            self.text(x, y, &[ch], 3, [160; 7]);
        }
        for (i, &ch) in b"SOFTWARE".iter().enumerate() {
            let (x, y) = Self::project(-32, [188, 156, 104, 72, -48, -80, -128, -160][i]);
            self.text(x, y, &[ch], 3, [160; 7]);
        }
    }
    // Lines 350-480 switch to the text origin and draw the large A and F.
    /// Draw the large lettering using the alternate text origin.
    fn banner(&mut self) {
        for y in 22..=57 {
            let w = match y {
                22 | 23 => 2,
                24 | 25 => 1,
                _ => 0,
            };
            if y <= 24 || (39..=44).contains(&y) {
                self.span(y, 4 + w, 16 - w, 6);
            } else {
                let end = match y {
                    25 => 9,
                    26 => 8,
                    _ => 6,
                };
                self.span(y, 4 + w, end, 6);
                self.span(y, 20 - end, 16 - w, 6);
            }
            self.span(
                y,
                144,
                match y {
                    22..=27 => 155,
                    39..=44 => 152,
                    _ => 146,
                },
                6,
            );
        }
        for (i, s) in [
            b"**************",
            b"*            *",
            b"*A&F Software*",
            b"*            *",
            b"**************",
        ]
        .iter()
        .enumerate()
        {
            self.text(23, 20 + i32::try_from(i).unwrap() * 8, *s, 6, [160; 7]);
        }
    }
    // DATA 780-930. Each triangle ends on the 45-degree diagonal.
    /// Reveal the diagonal rays at their recorded fields.
    fn rays(&mut self, t: usize) {
        // Field, first visible line, triangle coordinates.
        let rays = [
            Ray {
                field: 574,
                clip: 0,
                triangle: (180, 190, 280, 310),
            },
            Ray {
                field: 575,
                clip: 0,
                triangle: (185, -190, -280, 310),
            },
            Ray {
                field: 576,
                clip: 0,
                triangle: (-185, -190, -280, -310),
            },
            Ray {
                field: 578,
                clip: 0,
                triangle: (-180, 190, 280, -310),
            },
            Ray {
                field: 593,
                clip: 0,
                triangle: (130, 140, 200, 220),
            },
            Ray {
                field: 593,
                clip: 180,
                triangle: (130, -140, -200, 220),
            },
            Ray {
                field: 595,
                clip: 0,
                triangle: (-130, -140, -200, -220),
            },
            Ray {
                field: 596,
                clip: 0,
                triangle: (-133, 140, 200, -220),
            },
            Ray {
                field: 611,
                clip: 0,
                triangle: (75, 85, 145, 160),
            },
            Ray {
                field: 612,
                clip: 0,
                triangle: (78, -85, -145, 160),
            },
            Ray {
                field: 613,
                clip: 0,
                triangle: (-78, -85, -145, -160),
            },
            Ray {
                field: 614,
                clip: 97,
                triangle: (-75, 85, 145, -160),
            },
            Ray {
                field: 629,
                clip: 0,
                triangle: (20, 20, 90, 97),
            },
            Ray {
                field: 630,
                clip: 0,
                triangle: (20, -20, -90, 97),
            },
            Ray {
                field: 631,
                clip: 0,
                triangle: (-20, -20, -90, -97),
            },
            Ray {
                field: 632,
                clip: 113,
                triangle: (-20, 20, 90, -97),
            },
        ];
        for Ray {
            field,
            clip,
            triangle: (x, y, h, w),
        } in rays
        {
            if t < field {
                break;
            }
            let lines = (if t == field { clip } else { 0 })..256;
            self.clipped_triangle(
                Self::project(x, y),
                Self::project(h.abs() * w.signum(), h),
                Self::project(w, h),
                3,
                lines,
            );
        }
    }
}

/// Compose the graphics for the selected loader field.
pub fn draw(p: &mut [u32], t: usize) {
    let mut c = Canvas {
        ink: vec![0; 160 * 256],
    };
    if t < 509 {
        let step = if t >= 506 { t - 506 } else { t - 81 };
        let limit = match step {
            0 => [40, 40, if t == 506 { 36 } else { 35 }, 0, 0, 0, 0],
            1 => [72, 72, 72, 68, 64, 64, 64],
            2 => [104; 7],
            _ => [160; 7],
        };
        c.text(33, 231, b"Please wait!", 7, [160; 7]);
        for (y, split) in limit.into_iter().enumerate() {
            let start = (231 + y) * 160;
            let (prefix, suffix) = c.ink[start..start + 160].split_at_mut(split);
            if t >= 506 {
                prefix.fill(0);
            } else {
                suffix.fill(0);
            }
        }
    } else if t == 515 {
        c.span(75, 0, 6, 7);
    } else if t >= 522 {
        c.logo();
        if t >= 523 {
            c.banner();
        }
        c.rays(t);
        if t >= 672 {
            c.text(
                49,
                211,
                b"Presents",
                6,
                match t {
                    672 => [72, 72, 72, 72, 72, 68, 60],
                    673 => [104, 104, 104, 104, 96, 96, 96],
                    _ => [160; 7],
                },
            );
        }
        if t >= 700 {
            c.text(
                37,
                231,
                b"CHUCKIE EGG",
                6,
                match t {
                    700 => [60, 60, 60, 60, 60, 60, 56],
                    701 => [84; 7],
                    702 => [116; 7],
                    _ => [160; 7],
                },
            );
        }
    }
    expand_palette(c, p, t);
}

/// Resolve ink to output pixels including the mid-field palette switch.
fn expand_palette(c: Canvas, p: &mut [u32], t: usize) {
    for (i, ink) in c.ink.into_iter().enumerate() {
        // The blue palette entry takes effect during the scan of field 522.
        if t == 522
            && ink == 4
            && i / 160 < 101
            && !matches!((i / 160, i % 160), (99, 108) | (100, 60 | 108))
        {
            continue;
        }
        if ink != 0 {
            let j = i / 160 * 1280 + i % 160 * 4;
            for start in [j, j + 640] {
                p[start..start + 4].fill(color(u32::from(ink)));
            }
        }
    }
}
