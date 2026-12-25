use crate::display::color;

type Point = (i32, i32);
struct Canvas {
    ink: Vec<u8>,
}
impl Canvas {
    fn span(&mut self, y: i32, left: i32, right: i32, c: u8) {
        self.ink[(y * 160 + left) as usize..=(y * 160 + right) as usize].fill(c);
    }
    fn triangle(&mut self, a: Point, b: Point, c: Point, ink: u8) {
        self.clipped_triangle(a, b, c, ink, 0..256);
    }
    fn clipped_triangle(
        &mut self,
        a: Point,
        b: Point,
        c: Point,
        ink: u8,
        lines: std::ops::Range<i32>,
    ) {
        let mut edges = [(160, -1); 256];
        for (mut u, mut v) in [(a, b), (b, c), (c, a)] {
            if u.1 > v.1 {
                std::mem::swap(&mut u, &mut v);
            }
            let dx = (v.0 - u.0).abs();
            let dy = v.1 - u.1;
            let n = if dy == 0 { dx.max(1) } else { dy };
            for i in 0..=n {
                let x = u.0 + (v.0 - u.0).signum() * ((i * dx + n / 2) / n);
                let y = u.1 + (i * dy + n / 2) / n;
                let e = &mut edges[y as usize];
                e.0 = e.0.min(x);
                e.1 = e.1.max(x);
            }
        }
        for (y, (l, r)) in edges.into_iter().enumerate() {
            if r >= l && lines.contains(&(y as i32)) {
                self.span(y as i32, l, r, ink);
            }
        }
    }
    fn text(&mut self, x: i32, y: i32, s: &[u8], c: u8, clip: [i32; 7]) {
        for (i, &ch) in s.iter().enumerate() {
            let start = (ch as usize - 32) * 8;
            for (row, &limit) in clip.iter().enumerate() {
                let bits = include_bytes!("../assets/font.bin")[start + row];
                for j in 0..8 {
                    let col = x + i as i32 * 8 + j;
                    if col < limit && bits & (128 >> j) != 0 {
                        self.ink[(y + row as i32) as usize * 160 + col as usize] = c;
                    }
                }
            }
        }
    }

    fn logo(&mut self) {
        let point = |x: i32, y: i32| (81 + x.div_euclid(8), 131 - y.div_euclid(4));
        let vertices = include_bytes!(concat!(env!("OUT_DIR"), "/logo.bin"))
            .as_chunks::<2>()
            .0;
        let vertex = |i: usize| {
            let [x, y] = vertices[i];
            (x as i32, y as i32)
        };
        // Two triangle fans, then three strips around the perimeter.
        for (base, count, ink) in [(66, 24, 4), (0, 15, 3)] {
            for i in 0..count {
                self.triangle(
                    point(0, 0),
                    vertex(base + i),
                    vertex(base + (i + 1) % count),
                    ink,
                );
            }
        }
        for base in [16, 41, 66] {
            let mut a = vertex(base + 24);
            let mut b = vertex(base);
            for i in 0..=25 {
                let c = vertex(base + i % 24);
                self.triangle(a, b, c, 3);
                a = b;
                b = c;
            }
        }
        for (x, ch) in [(-188, b'A'), (-104, b'F'), (48, b'A'), (128, b'F')] {
            let (x, y) = point(x, 16);
            self.text(x, y, &[ch], 3, [160; 7]);
        }
        for (i, &ch) in b"SOFTWARE".iter().enumerate() {
            let (x, y) = point(-32, [188, 156, 104, 72, -48, -80, -128, -160][i]);
            self.text(x, y, &[ch], 3, [160; 7]);
        }
    }
    // Lines 350-480 switch to the text origin and draw the large A and F.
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
            self.text(23, 20 + i as i32 * 8, *s, 6, [160; 7]);
        }
    }
    // DATA 780-930. Each triangle ends on the 45-degree diagonal.
    fn rays(&mut self, t: usize) {
        let data: [(i32, i32, i32, i32); 16] = [
            (180, 190, 280, 310),
            (185, -190, -280, 310),
            (-185, -190, -280, -310),
            (-180, 190, 280, -310),
            (130, 140, 200, 220),
            (130, -140, -200, 220),
            (-130, -140, -200, -220),
            (-133, 140, 200, -220),
            (75, 85, 145, 160),
            (78, -85, -145, 160),
            (-78, -85, -145, -160),
            (-75, 85, 145, -160),
            (20, 20, 90, 97),
            (20, -20, -90, 97),
            (-20, -20, -90, -97),
            (-20, 20, 90, -97),
        ];
        let point = |x: i32, y: i32| (81 + x.div_euclid(8), 131 - y.div_euclid(4));
        for (i, (x, y, h, w)) in data.into_iter().enumerate() {
            if t < [
                574, 575, 576, 578, 593, 593, 595, 596, 611, 612, 613, 614, 629, 630, 631, 632,
            ][i]
            {
                break;
            }
            // The scan beam crosses three PLOT calls mid-triangle.
            let lines = match (t, i) {
                (593, 5) => 180..256,
                (614, 11) => 97..256,
                (632, 15) => 113..256,
                _ => 0..256,
            };
            self.clipped_triangle(
                point(x, y),
                point(h.abs() * w.signum(), h),
                point(w, h),
                3,
                lines,
            );
        }
    }
}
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
        for y in 0..7 {
            for x in 0..160 {
                if (x < limit[y]) == (t >= 506) {
                    c.ink[(231 + y) * 160 + x] = 0;
                }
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
                p[start..start + 4].fill(color(ink as u32));
            }
        }
    }
}
