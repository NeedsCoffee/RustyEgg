//! Independent layout decoder for the recorded board images. Keep it separate from production drawing.

const LEVELS: &[u8] = include_bytes!("fixtures/levels.bin");
const SPRITES: &[u8] = include_bytes!("fixtures/sprites.bin");

/// Reference board and screen reconstructed from fixture bytes.
pub struct Layout {
    pub screen: [u8; 20480],
    pub cells: [u8; 512],
    pub starts: [u8; 10],
    pub lift: Option<u8>,
    pub eggs: u8,
    pub hens: u8,
}

impl Layout {
    // &2E9C..&2F38, before the first input scan.
    /// Place moving objects at their initial positions.
    pub fn draw_initial_actors(&mut self, round: u8) {
        if let Some(x) = self.lift {
            for y in [8, 90] {
                self.draw(5, x.into(), y, 2);
            }
        }
        self.draw(15, 4, 204, 32);
        let count = match round {
            1 => 0,
            3.. => 5,
            _ => self.hens,
        };
        for i in 0..usize::from(count) {
            let x = self.starts[i].wrapping_mul(8);
            let y = self.starts[i + 5].wrapping_mul(8).wrapping_add(20);
            self.draw(21, x.into(), y.into(), 128);
        }
        self.draw(6, 60, 32, 32);
    }
    // &1902, &1987, &19DB. Two interleaved MODE 2 pixels per byte.
    /// Toggle a fixture sprite directly in packed memory.
    fn draw(&mut self, id: usize, x: usize, y: usize, ink: u8) {
        let d = &SPRITES[id * 4..];
        let stride = (d[0] as usize).div_ceil(8);
        let start = u16::from_le_bytes([d[2], d[3]]) as usize - 0x1100;
        for row in 0..d[1] as usize {
            let line = 255 - y + row;
            for bit in 0..stride * 8 {
                if SPRITES[start + row * stride + bit / 8] & (128 >> (bit % 8)) != 0 {
                    let px = x + bit;
                    self.screen[line / 8 * 640 + px / 2 * 8 + line % 8] ^= ink >> (px % 2);
                }
            }
        }
    }

    /// Draw one tile in game coordinates.
    fn tile(&mut self, x: u8, y: u8, id: usize, ink: u8) {
        self.draw(id, x as usize * 8, y as usize * 8 + 7, ink);
    }

    /// Decode spans, items and actor starts from the selected layout record.
    pub fn new(index: usize, open: bool) -> Self {
        assert!(index < 8);
        let ptr = &LEVELS[index * 2..];
        let offset = u16::from_le_bytes([ptr[0], ptr[1]]) as usize - 0xcc0;
        let data = &LEVELS[offset..];
        let mut bytes = data[5..].iter().copied();
        let mut next = || bytes.next().unwrap();
        let mut layout = Self {
            screen: [0; 20480],
            cells: [0; 512],
            starts: [0; 10],
            lift: None,
            eggs: 0,
            hens: data[4],
        };
        // &1B70 through &1BF9. Platform and ladder endpoints are inclusive.
        for _ in 0..data[0] {
            let y = next();
            for x in next()..=next() {
                layout.cells[cell(x, y)] = 1;
                layout.tile(x, y, 1, 10);
            }
        }
        for _ in 0..data[1] {
            let x = next();
            for y in next()..=next() {
                let old = layout.cells[cell(x, y)];
                if old != 0 {
                    layout.tile(x, y, old as usize, 10);
                }
                layout.cells[cell(x, y)] = old | 2;
                layout.tile(x, y, 2, 8);
            }
        }
        if data[2] != 0 {
            layout.lift = Some(next() * 8);
        }
        // &1C0A and &1C51, fresh player with no collected items.
        for (count, flag, id, ink) in [(12, 4, 3, 2), (data[3], 8, 4, 8)] {
            for i in 0..count {
                let (x, y) = (next(), next());
                layout.cells[cell(x, y)] = (i << 4) | flag;
                layout.tile(x, y, id, ink);
                if flag == 4 {
                    layout.eggs += 1;
                }
            }
        }
        layout.draw(19 + usize::from(open), 0, 220, 32);
        for i in 0..5 {
            layout.starts[i] = next();
            layout.starts[i + 5] = next();
        }
        layout
    }
}
/// Address a board cell in row-major order.
fn cell(x: u8, y: u8) -> usize {
    y as usize * 20 + x as usize
}

#[test]
fn original_layouts() {
    for i in 0..8 {
        let capture = std::fs::read(format!("tests/fixtures/layout-{i}.bin")).unwrap();
        let l = Layout::new(i, capture[0] != 0);
        let actual = [&[l.eggs][..], &l.starts, &l.cells, &l.screen].concat();
        assert_eq!(actual.len(), capture.len() - 1);
        for (offset, (&a, &b)) in actual.iter().zip(&capture[1..]).enumerate() {
            assert_eq!(a, b, "layout {i} capture offset {}", offset + 1);
        }
    }
}
