//! Game assets in draw order. Surcharges preserve the reference animation timing.
pub(super) struct Layout {
    pub platforms: &'static [[u8; 3]],
    pub ladders: &'static [[u8; 3]],
    pub lift: Option<u8>,
    pub eggs: [[u8; 2]; 12],
    pub grain: &'static [[u8; 2]],
    pub hen_count: u8,
    pub starts: [[u8; 2]; 5],
    pub read_surcharge: u64,
    #[cfg(test)]
    pub address: u16,
}
#[cfg(test)]
impl Layout {
    pub fn original_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![
            self.platforms.len() as u8,
            self.ladders.len() as u8,
            u8::from(self.lift.is_some()),
            self.grain.len() as u8,
            self.hen_count,
        ];
        bytes.extend(self.platforms.as_flattened());
        bytes.extend(self.ladders.as_flattened());
        bytes.extend(self.lift);
        bytes.extend(self.eggs.as_flattened());
        bytes.extend(self.grain.as_flattened());
        bytes.extend(self.starts.as_flattened());
        bytes
    }
}
pub(super) const LAYOUT_COUNT: u8 = 8;
pub(super) static LAYOUTS: [Layout; LAYOUT_COUNT as usize] = [
    Layout {
        platforms: &[
            [1, 0, 19],
            [6, 1, 18],
            [11, 2, 8],
            [11, 14, 18],
            [12, 9, 10],
            [13, 11, 12],
            [14, 13, 14],
            [15, 15, 16],
            [16, 3, 7],
            [17, 9, 11],
            [21, 5, 9],
            [21, 11, 16],
            [21, 18, 19],
        ],
        ladders: &[[3, 7, 13], [7, 2, 23], [11, 2, 8], [16, 2, 8]],
        lift: None,
        eggs: [
            [4, 2],
            [1, 7],
            [13, 7],
            [18, 7],
            [2, 12],
            [10, 13],
            [17, 12],
            [4, 17],
            [10, 18],
            [6, 22],
            [13, 22],
            [19, 22],
        ],
        grain: &[
            [2, 2],
            [13, 2],
            [5, 7],
            [14, 7],
            [5, 12],
            [15, 12],
            [16, 16],
            [11, 18],
            [9, 22],
            [14, 22],
        ],
        hen_count: 2,
        starts: [[5, 17], [8, 22], [4, 12], [6, 7], [12, 2]],
        read_surcharge: 62,
        #[cfg(test)]
        address: 3280,
    },
    Layout {
        platforms: &[
            [1, 0, 3],
            [1, 5, 19],
            [6, 0, 6],
            [6, 8, 10],
            [6, 12, 14],
            [6, 16, 19],
            [11, 0, 3],
            [11, 5, 14],
            [11, 16, 19],
            [16, 0, 10],
            [16, 12, 19],
            [21, 4, 10],
            [21, 12, 19],
        ],
        ladders: &[
            [2, 2, 18],
            [4, 17, 23],
            [6, 7, 18],
            [9, 2, 8],
            [9, 12, 23],
            [13, 12, 18],
            [17, 2, 13],
            [17, 17, 23],
        ],
        lift: None,
        eggs: [
            [5, 2],
            [12, 2],
            [0, 7],
            [4, 7],
            [13, 7],
            [0, 12],
            [7, 12],
            [19, 12],
            [7, 17],
            [7, 22],
            [15, 22],
            [19, 22],
        ],
        grain: &[
            [0, 2],
            [3, 2],
            [15, 2],
            [16, 7],
            [0, 17],
            [10, 17],
            [12, 22],
        ],
        hen_count: 3,
        starts: [[6, 22], [1, 2], [18, 12], [11, 12], [13, 22]],
        read_surcharge: 0,
        #[cfg(test)]
        address: 3390,
    },
    Layout {
        platforms: &[
            [1, 0, 2],
            [2, 3, 4],
            [1, 7, 9],
            [1, 11, 19],
            [5, 15, 18],
            [10, 0, 4],
            [15, 0, 3],
            [19, 3, 4],
            [6, 7, 10],
            [6, 12, 12],
            [7, 14, 14],
            [8, 15, 15],
            [9, 17, 17],
            [10, 18, 19],
            [12, 12, 13],
            [12, 15, 15],
            [15, 18, 19],
            [16, 17, 17],
            [17, 15, 15],
            [18, 12, 13],
            [19, 7, 11],
            [21, 13, 15],
            [20, 16, 16],
            [20, 18, 19],
        ],
        ladders: &[
            [1, 2, 12],
            [3, 11, 21],
            [8, 7, 21],
            [10, 7, 21],
            [13, 19, 23],
            [18, 2, 7],
            [19, 11, 17],
        ],
        lift: Some(5),
        eggs: [
            [4, 3],
            [15, 2],
            [16, 6],
            [4, 11],
            [4, 20],
            [9, 7],
            [15, 9],
            [15, 13],
            [1, 16],
            [17, 17],
            [19, 18],
            [19, 21],
        ],
        grain: &[
            [2, 2],
            [2, 11],
            [7, 7],
            [7, 20],
            [0, 16],
            [13, 2],
            [12, 19],
            [15, 18],
            [13, 13],
            [18, 21],
        ],
        hen_count: 3,
        starts: [[2, 16], [9, 20], [17, 6], [0, 2], [8, 7]],
        read_surcharge: 75,
        #[cfg(test)]
        address: 3506,
    },
    Layout {
        platforms: &[
            [1, 0, 4],
            [1, 6, 10],
            [1, 13, 19],
            [6, 0, 4],
            [6, 7, 10],
            [6, 13, 17],
            [5, 19, 19],
            [12, 0, 1],
            [13, 3, 3],
            [14, 5, 5],
            [15, 7, 8],
            [11, 7, 8],
            [11, 13, 16],
            [10, 18, 19],
            [16, 8, 10],
            [17, 0, 0],
            [18, 2, 2],
            [19, 3, 3],
            [20, 4, 4],
            [21, 5, 5],
            [21, 7, 10],
            [16, 13, 14],
            [16, 16, 16],
            [16, 18, 19],
            [21, 13, 15],
            [21, 17, 19],
        ],
        ladders: &[
            [3, 2, 8],
            [8, 2, 23],
            [14, 12, 23],
            [15, 2, 8],
            [19, 16, 23],
        ],
        lift: Some(11),
        eggs: [
            [0, 2],
            [0, 13],
            [0, 18],
            [7, 7],
            [9, 17],
            [13, 2],
            [16, 7],
            [13, 12],
            [19, 11],
            [17, 16],
            [16, 21],
            [16, 24],
        ],
        grain: &[[0, 7], [10, 2], [18, 2], [5, 15], [9, 22], [13, 22]],
        hen_count: 4,
        starts: [[10, 22], [17, 22], [17, 2], [4, 2], [10, 7]],
        read_surcharge: 0,
        #[cfg(test)]
        address: 3659,
    },
    Layout {
        platforms: &[
            [1, 0, 1],
            [1, 3, 11],
            [1, 13, 15],
            [1, 18, 19],
            [6, 0, 5],
            [6, 9, 12],
            [6, 14, 15],
            [11, 0, 5],
            [11, 10, 15],
            [11, 19, 19],
            [16, 0, 5],
            [21, 3, 7],
            [20, 9, 9],
            [19, 11, 13],
            [18, 14, 14],
            [22, 12, 15],
            [21, 18, 19],
        ],
        ladders: &[
            [3, 2, 8],
            [2, 12, 18],
            [4, 12, 23],
            [7, 2, 7],
            [7, 10, 17],
            [10, 2, 8],
            [12, 7, 13],
            [12, 20, 24],
            [14, 2, 8],
        ],
        lift: Some(16),
        eggs: [
            [0, 2],
            [0, 7],
            [0, 12],
            [0, 17],
            [5, 7],
            [5, 22],
            [9, 11],
            [13, 6],
            [11, 20],
            [13, 23],
            [19, 12],
            [19, 22],
        ],
        grain: &[
            [4, 2],
            [5, 2],
            [6, 2],
            [13, 2],
            [15, 2],
            [18, 2],
            [10, 12],
            [15, 12],
            [3, 22],
            [6, 22],
            [7, 22],
            [15, 23],
            [18, 22],
        ],
        hen_count: 4,
        starts: [[1, 7], [3, 12], [1, 17], [14, 12], [15, 7]],
        read_surcharge: 108,
        #[cfg(test)]
        address: 3804,
    },
    Layout {
        platforms: &[
            [1, 0, 2],
            [1, 6, 8],
            [1, 11, 14],
            [6, 0, 1],
            [6, 3, 5],
            [6, 12, 14],
            [11, 2, 7],
            [11, 12, 17],
            [10, 17, 19],
            [16, 0, 5],
            [16, 16, 19],
            [21, 6, 6],
            [21, 8, 8],
            [20, 12, 17],
            [22, 17, 19],
            [2, 17, 17],
        ],
        ladders: &[
            [0, 2, 8],
            [4, 4, 18],
            [14, 7, 13],
            [14, 19, 23],
            [17, 2, 13],
            [17, 16, 24],
        ],
        lift: Some(9),
        eggs: [
            [2, 2],
            [16, 2],
            [5, 7],
            [12, 7],
            [12, 12],
            [16, 12],
            [7, 17],
            [3, 21],
            [6, 22],
            [12, 21],
            [19, 17],
            [19, 23],
        ],
        grain: &[
            [11, 2],
            [12, 2],
            [13, 2],
            [14, 2],
            [0, 17],
            [2, 17],
            [3, 17],
            [7, 12],
            [19, 11],
        ],
        hen_count: 4,
        starts: [[1, 17], [1, 2], [18, 17], [13, 7], [18, 11]],
        read_surcharge: 0,
        #[cfg(test)]
        address: 3948,
    },
    Layout {
        platforms: &[
            [21, 11, 16],
            [16, 0, 4],
            [16, 6, 7],
            [11, 0, 2],
            [6, 1, 3],
            [4, 0, 1],
            [1, 3, 4],
            [2, 5, 6],
            [1, 7, 8],
            [2, 9, 9],
            [3, 9, 9],
            [3, 12, 12],
            [8, 5, 8],
            [9, 5, 5],
            [10, 5, 5],
            [11, 5, 5],
            [12, 5, 5],
            [11, 8, 8],
            [12, 8, 8],
            [15, 12, 15],
            [11, 10, 11],
            [9, 14, 16],
            [2, 15, 16],
        ],
        ladders: &[
            [1, 2, 18],
            [3, 2, 8],
            [5, 20, 24],
            [7, 20, 24],
            [9, 20, 24],
            [13, 16, 23],
            [15, 10, 17],
        ],
        lift: Some(18),
        eggs: [
            [6, 23],
            [8, 23],
            [10, 23],
            [15, 22],
            [7, 17],
            [2, 3],
            [7, 9],
            [11, 12],
            [16, 15],
            [16, 10],
            [12, 4],
            [17, 2],
        ],
        grain: &[[2, 7], [3, 17], [8, 9], [12, 22]],
        hen_count: 3,
        starts: [[13, 22], [1, 17], [14, 10], [0, 5], [2, 12]],
        read_surcharge: 114,
        #[cfg(test)]
        address: 4072,
    },
    Layout {
        platforms: &[
            [1, 0, 19],
            [6, 2, 4],
            [6, 7, 13],
            [6, 16, 18],
            [11, 2, 5],
            [11, 8, 12],
            [11, 15, 18],
            [16, 3, 6],
            [16, 9, 11],
            [16, 14, 17],
            [21, 3, 3],
            [21, 6, 6],
            [21, 8, 12],
            [21, 14, 14],
            [21, 17, 17],
        ],
        ladders: &[
            [3, 2, 8],
            [17, 2, 8],
            [10, 7, 13],
            [4, 12, 18],
            [16, 12, 18],
            [10, 17, 23],
        ],
        lift: None,
        eggs: [
            [5, 6],
            [15, 6],
            [6, 11],
            [14, 11],
            [8, 16],
            [12, 16],
            [5, 21],
            [15, 21],
            [7, 21],
            [13, 21],
            [3, 24],
            [17, 24],
        ],
        grain: &[
            [1, 2],
            [2, 2],
            [4, 2],
            [5, 2],
            [6, 2],
            [8, 2],
            [9, 2],
            [10, 2],
            [11, 2],
            [12, 2],
            [13, 2],
            [14, 2],
            [15, 2],
            [16, 2],
            [18, 2],
            [19, 2],
        ],
        hen_count: 3,
        starts: [[17, 2], [10, 12], [10, 22], [3, 17], [17, 17]],
        read_surcharge: 0,
        #[cfg(test)]
        address: 4210,
    },
];
pub(super) struct Sprite {
    pub rows: &'static [u8],
    pub stride: usize,
    pub read_surcharge: u64,
    #[cfg(test)]
    pub address: u16,
}
pub(super) static SPRITES: [Sprite; 54] = [
    Sprite {
        rows: &[251, 0, 191, 0, 239, 0, 0, 0],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4608,
    },
    Sprite {
        rows: &[66, 66, 66, 66, 126, 66, 66, 66],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4616,
    },
    Sprite {
        rows: &[0, 56, 108, 94, 126, 124, 56, 0],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4624,
    },
    Sprite {
        rows: &[0, 0, 0, 8, 20, 42, 85, 0],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4632,
    },
    Sprite {
        rows: &[31, 248, 31, 248, 27, 216, 17, 136],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4640,
    },
    Sprite {
        rows: &[
            24, 60, 255, 52, 60, 16, 24, 60, 110, 110, 110, 110, 60, 24, 16, 24,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4648,
    },
    Sprite {
        rows: &[
            24, 60, 255, 52, 60, 16, 24, 60, 110, 110, 118, 118, 60, 56, 74, 36,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4664,
    },
    Sprite {
        rows: &[
            24, 60, 255, 52, 60, 16, 24, 60, 110, 110, 94, 94, 60, 56, 74, 36,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4680,
    },
    Sprite {
        rows: &[
            24, 60, 255, 44, 60, 8, 24, 60, 118, 118, 118, 118, 60, 24, 8, 24,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4696,
    },
    Sprite {
        rows: &[
            24, 60, 255, 44, 60, 8, 24, 60, 118, 118, 110, 110, 60, 28, 82, 36,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4712,
    },
    Sprite {
        rows: &[
            24, 60, 255, 44, 60, 8, 24, 60, 118, 118, 122, 122, 60, 28, 82, 36,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4728,
    },
    Sprite {
        rows: &[
            24, 60, 255, 60, 60, 24, 24, 189, 255, 126, 126, 126, 60, 36, 36, 102,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4744,
    },
    Sprite {
        rows: &[
            24, 60, 255, 60, 61, 25, 25, 61, 255, 254, 254, 254, 188, 62, 32, 32, 32, 96,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4760,
    },
    Sprite {
        rows: &[
            24, 60, 255, 60, 188, 152, 152, 188, 255, 127, 127, 127, 61, 124, 4, 4, 4, 6,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4778,
    },
    Sprite {
        rows: &[
            0, 112, 0, 248, 1, 232, 1, 239, 1, 255, 1, 248, 0, 240, 0, 224, 0, 96, 14, 112, 31,
            112, 63, 248, 127, 248, 255, 120, 255, 184, 191, 188, 191, 188, 223, 188, 111, 124,
            118, 252, 57, 248, 31, 248, 15, 240, 3, 224,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4796,
    },
    Sprite {
        rows: &[
            0, 112, 0, 249, 1, 234, 1, 236, 1, 252, 1, 250, 0, 241, 0, 224, 0, 96, 14, 112, 31,
            112, 63, 248, 113, 248, 238, 120, 223, 184, 191, 252, 255, 252, 255, 252, 127, 252,
            127, 252, 63, 248, 31, 248, 15, 240, 3, 224,
        ],
        stride: 2,
        read_surcharge: 4,
        #[cfg(test)]
        address: 4844,
    },
    Sprite {
        rows: &[
            14, 0, 31, 0, 23, 128, 247, 128, 255, 128, 31, 128, 15, 0, 7, 0, 6, 0, 14, 112, 14,
            248, 31, 252, 31, 254, 30, 255, 29, 255, 61, 253, 61, 253, 61, 251, 62, 246, 63, 110,
            31, 156, 31, 248, 15, 240, 7, 192,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4892,
    },
    Sprite {
        rows: &[
            14, 0, 159, 0, 87, 128, 55, 128, 63, 128, 95, 128, 143, 0, 7, 0, 6, 0, 14, 112, 14,
            248, 31, 252, 31, 142, 30, 119, 29, 251, 63, 253, 63, 255, 63, 255, 63, 254, 63, 254,
            31, 252, 31, 248, 15, 240, 7, 192,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 4940,
    },
    Sprite {
        rows: &[
            0, 56, 0, 0, 68, 0, 0, 68, 0, 0, 68, 0, 0, 56, 0, 0, 16, 0, 0, 254, 0, 3, 125, 128, 12,
            214, 96, 17, 85, 16, 34, 84, 136, 36, 146, 72, 68, 146, 68, 72, 146, 36, 136, 146, 34,
            137, 17, 34, 209, 16, 22, 177, 16, 10, 153, 0, 2, 151, 0, 2, 145, 224, 2, 145, 0, 2,
            145, 16, 2, 145, 16, 18, 145, 16, 18, 145, 16, 18, 144, 0, 18, 144, 0, 18, 144, 0, 18,
            208, 0, 22, 176, 0, 26, 144, 0, 50, 144, 0, 18, 144, 0, 18, 144, 0, 18, 144, 0, 18,
            144, 0, 18, 144, 0, 18, 145, 0, 18, 145, 1, 18, 145, 17, 18, 145, 17, 18, 209, 17, 18,
            81, 17, 20, 49, 17, 24, 25, 17, 48, 7, 17, 192, 0, 254, 0,
        ],
        stride: 3,
        read_surcharge: 4,
        #[cfg(test)]
        address: 4988,
    },
    Sprite {
        rows: &[
            0, 56, 0, 0, 68, 0, 0, 68, 0, 0, 68, 0, 0, 56, 0, 0, 16, 0, 0, 254, 0, 3, 125, 128, 12,
            214, 96, 17, 85, 16, 34, 84, 136, 36, 146, 72, 68, 146, 68, 72, 146, 36, 136, 146, 34,
            137, 17, 34, 209, 17, 22, 177, 17, 26, 153, 17, 50, 151, 17, 210, 145, 255, 18, 145,
            17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18,
            145, 17, 18, 209, 17, 22, 177, 17, 26, 153, 17, 50, 151, 17, 210, 145, 255, 18, 145,
            17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18, 145, 17, 18,
            145, 17, 18, 209, 17, 18, 81, 17, 20, 49, 17, 24, 25, 17, 48, 7, 17, 192, 0, 254, 0,
        ],
        stride: 3,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5132,
    },
    Sprite {
        rows: &[
            12, 27, 28, 8, 8, 4, 4, 2, 50, 123, 127, 127, 127, 62, 24, 16, 16, 16, 16, 24,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5276,
    },
    Sprite {
        rows: &[
            13, 26, 29, 8, 8, 4, 4, 2, 50, 123, 127, 127, 127, 62, 24, 40, 40, 68, 69, 34,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5296,
    },
    Sprite {
        rows: &[
            48, 216, 56, 16, 16, 32, 32, 64, 76, 222, 254, 254, 254, 124, 24, 8, 8, 8, 8, 24,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5316,
    },
    Sprite {
        rows: &[
            176, 88, 184, 16, 16, 32, 32, 64, 76, 222, 254, 254, 254, 124, 24, 20, 20, 34, 162, 68,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5336,
    },
    Sprite {
        rows: &[
            24, 60, 60, 60, 24, 24, 24, 60, 126, 126, 126, 126, 126, 60, 60, 36, 36, 38, 32, 96,
        ],
        stride: 1,
        read_surcharge: 4,
        #[cfg(test)]
        address: 5356,
    },
    Sprite {
        rows: &[
            24, 60, 60, 60, 24, 24, 24, 60, 126, 126, 126, 126, 126, 60, 60, 36, 36, 100, 4, 4, 4,
            6,
        ],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5376,
    },
    Sprite {
        rows: &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 56, 48, 40, 120, 120, 124, 196, 127, 194, 127,
            128, 63, 0, 63, 0, 31, 0, 22, 0, 16, 0, 16, 0, 16, 0, 24, 0,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5398,
    },
    Sprite {
        rows: &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 48, 0, 120, 0, 124, 0, 126, 0, 127, 248, 63,
            244, 63, 20, 31, 8, 22, 8, 16, 8, 16, 0, 16, 0, 24, 0,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5438,
    },
    Sprite {
        rows: &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 28, 0, 20, 12, 30, 30, 35, 62, 67, 254, 1, 254, 0,
            252, 0, 252, 0, 248, 0, 104, 0, 8, 0, 8, 0, 8, 0, 24,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5478,
    },
    Sprite {
        rows: &[
            0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 12, 0, 30, 0, 62, 0, 126, 31, 254, 47,
            252, 40, 252, 16, 248, 16, 104, 16, 8, 0, 8, 0, 8, 0, 24,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5518,
    },
    Sprite {
        rows: &[96, 144, 144, 144, 144, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5558,
    },
    Sprite {
        rows: &[32, 96, 32, 32, 32, 32, 112],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5565,
    },
    Sprite {
        rows: &[96, 144, 16, 32, 64, 128, 240],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5572,
    },
    Sprite {
        rows: &[96, 144, 16, 32, 16, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5579,
    },
    Sprite {
        rows: &[128, 128, 160, 160, 240, 32, 32],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5586,
    },
    Sprite {
        rows: &[240, 128, 224, 16, 16, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5593,
    },
    Sprite {
        rows: &[96, 144, 128, 224, 144, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5600,
    },
    Sprite {
        rows: &[240, 16, 16, 32, 32, 64, 64],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5607,
    },
    Sprite {
        rows: &[96, 144, 144, 96, 144, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5614,
    },
    Sprite {
        rows: &[96, 144, 144, 112, 16, 144, 96],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5621,
    },
    Sprite {
        rows: &[
            255, 255, 248, 136, 137, 136, 187, 170, 184, 187, 170, 184, 139, 169, 152, 235, 170,
            184, 235, 170, 184, 136, 138, 136, 255, 255, 248,
        ],
        stride: 3,
        read_surcharge: 4,
        #[cfg(test)]
        address: 5628,
    },
    Sprite {
        rows: &[
            255, 255, 255, 254, 255, 255, 255, 254, 255, 255, 255, 254, 255, 255, 255, 254, 255,
            255, 255, 254, 255, 255, 255, 254, 255, 255, 255, 254, 255, 255, 255, 254, 255, 255,
            255, 254,
        ],
        stride: 4,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5655,
    },
    Sprite {
        rows: &[
            255, 255, 255, 255, 155, 218, 137, 255, 171, 170, 186, 255, 171, 170, 186, 255, 155,
            141, 153, 255, 187, 173, 186, 255, 187, 173, 186, 255, 184, 173, 138, 255, 255, 255,
            255, 255,
        ],
        stride: 4,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5691,
    },
    Sprite {
        rows: &[
            255, 255, 255, 255, 252, 184, 168, 191, 255, 252, 187, 171, 191, 255, 252, 187, 171,
            191, 255, 252, 185, 169, 191, 255, 252, 187, 171, 191, 255, 252, 187, 219, 191, 255,
            252, 136, 216, 143, 255, 252, 255, 255, 255, 255, 252,
        ],
        stride: 5,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5727,
    },
    Sprite {
        rows: &[
            255, 255, 255, 255, 255, 240, 152, 181, 71, 255, 255, 240, 170, 149, 95, 255, 255, 240,
            170, 149, 95, 255, 255, 240, 154, 165, 71, 255, 255, 240, 170, 165, 119, 255, 255, 240,
            170, 181, 119, 255, 255, 240, 152, 180, 71, 255, 255, 240, 255, 255, 255, 255, 255,
            240,
        ],
        stride: 6,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5772,
    },
    Sprite {
        rows: &[
            255, 255, 255, 255, 192, 138, 72, 255, 255, 192, 218, 75, 255, 255, 192, 218, 171, 255,
            255, 192, 218, 169, 255, 255, 192, 218, 171, 255, 255, 192, 218, 235, 255, 255, 192,
            218, 232, 255, 255, 192, 255, 255, 255, 255, 192,
        ],
        stride: 5,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5826,
    },
    Sprite {
        rows: &[64, 224, 0],
        stride: 1,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5871,
    },
    Sprite {
        rows: &[
            3, 128, 15, 224, 31, 240, 31, 248, 63, 248, 63, 252, 127, 252, 127, 252, 126, 124, 124,
            56, 248, 24, 248, 0, 240, 0, 240, 0, 240, 0, 240, 0, 240, 0, 240, 0, 248, 0, 248, 24,
            124, 56, 126, 124, 127, 252, 127, 252, 63, 252, 63, 248, 31, 248, 31, 240, 15, 224, 3,
            128,
        ],
        stride: 2,
        read_surcharge: 4,
        #[cfg(test)]
        address: 5874,
    },
    Sprite {
        rows: &[
            96, 24, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240,
            60, 240, 60, 240, 60, 255, 252, 255, 252, 255, 252, 255, 252, 255, 252, 255, 252, 240,
            60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60,
            240, 60, 96, 24,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5934,
    },
    Sprite {
        rows: &[
            96, 24, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240,
            60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60, 240, 60,
            240, 60, 240, 60, 240, 60, 248, 124, 252, 252, 255, 252, 255, 252, 255, 252, 127, 248,
            127, 248, 63, 240,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 5994,
    },
    Sprite {
        rows: &[
            96, 16, 240, 56, 240, 56, 240, 124, 240, 124, 240, 252, 240, 252, 241, 248, 241, 248,
            243, 240, 243, 240, 247, 224, 255, 224, 255, 192, 255, 128, 255, 192, 255, 192, 255,
            224, 255, 224, 243, 240, 243, 240, 241, 248, 241, 248, 240, 252, 240, 252, 240, 124,
            240, 124, 240, 56, 240, 56, 96, 16,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 6054,
    },
    Sprite {
        rows: &[
            127, 248, 255, 252, 255, 252, 255, 252, 255, 252, 127, 248, 7, 128, 7, 128, 7, 128, 7,
            128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7, 128, 7,
            128, 7, 128, 7, 128, 7, 128, 127, 248, 255, 252, 255, 252, 255, 252, 255, 252, 127,
            248,
        ],
        stride: 2,
        read_surcharge: 4,
        #[cfg(test)]
        address: 6114,
    },
    Sprite {
        rows: &[
            63, 248, 127, 252, 127, 252, 255, 252, 255, 252, 255, 248, 248, 0, 240, 0, 240, 0, 240,
            0, 240, 0, 240, 0, 255, 224, 255, 240, 255, 240, 255, 240, 255, 240, 255, 224, 240, 0,
            240, 0, 240, 0, 240, 0, 240, 0, 248, 0, 255, 248, 255, 252, 255, 252, 127, 252, 127,
            252, 63, 248,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 6174,
    },
    Sprite {
        rows: &[
            3, 128, 15, 224, 31, 240, 31, 248, 63, 248, 63, 252, 127, 252, 127, 252, 126, 124, 124,
            56, 248, 24, 248, 0, 240, 0, 240, 0, 240, 0, 240, 0, 240, 248, 240, 248, 248, 252, 248,
            124, 124, 60, 126, 60, 127, 124, 127, 252, 63, 252, 63, 252, 31, 252, 31, 248, 15, 248,
            3, 240,
        ],
        stride: 2,
        read_surcharge: 0,
        #[cfg(test)]
        address: 6234,
    },
];
#[derive(Clone, Copy)]
pub(super) enum Caption {
    Up,
    Down,
    Left,
    Right,
    Jump,
    Shift,
    Control,
    Keys,
    Selection,
    Pause,
    Scores,
    ScoreLine(u16),
    NameLine(u16),
    EnterName,
    GetReady,
    GameOver,
    Player,
    Palette([u8; 2]),
    PlayerCount,
    Instructions,
    Tab,
    CapsLock,
    ShiftLock,
    Escape,
    Space,
    Delete,
    Return,
    Copy,
    LeftArrow,
    RightArrow,
    DownArrow,
    UpArrow,
}
impl Caption {
    pub const fn content(self) -> (&'static [u8], u64) {
        match self {
Self::Up=>(b"\x19\x04\xc4\x00\xbc\x02Up .. ",0),
Self::Down=>(b"\x19\x04@\x00l\x02Down .. ",0),
Self::Left=>(b"\x19\x04@\x00\x1c\x02Left .. ",7),
Self::Right=>(b"\x19\x04\x00\x00\xcc\x01Right .. ",0),
Self::Jump=>(b"\x19\x04@\x00|\x01Jump .. ",0),
Self::Shift=>(b"Shift",0),
Self::Control=>(b"Control",0),
Self::Keys=>(b"\x19\x04\x00\x02 \x03\x12\x00\x04KEYS\x12\x00\x08",9),
Self::Selection=>(b"\x10\x12\x00\x04\x19\x04\xe0\x01\xb6\x03K E Y\x19\x04`\x00R\x03S E L E C T I O N\x12\x00\x02",0),
Self::Pause=>(b"\x12\x00\x02\x19\x04@\x00\x18\x01Hold .. 'H'\x19\x04\x00\x00\xc8\x00Abort .. Escape +'H'",0),
Self::Scores=>(b"\x12\x00\x01\x19\x04 \x01 \x03HIGH SCORES\x12\x00\x03",0),
Self::ScoreLine(_)=>(b"\x19\x04 \x00\x00\x00",0),
Self::NameLine(_)=>(b"\x12\x00\x01\x19\x04\xa0\x02\x00\x00>",0),
Self::EnterName=>(b"\x18\x00\x00\x00\x00\xff\x04|\x03\x10\x1a\x12\x00\x01\x19\x04\xa0\x00\xa0\x00ENTER YOUR NAME\x19\x04\x80\x01d\x00\x12\x00\x02Player ",0),
Self::GetReady=>(b"\x10\x19\x04`\x01\xf4\x01\x12\x00\x04Get Ready\x12\x00\x08",0),
Self::GameOver=>(b"\x18\x00\x01P\x01\x00\x04\x14\x02\x10\x1a\x19\x04`\x01\xf4\x01\x12\x00\x08GAME OVER",0),
Self::Player=>(b"\x19\x04\x80\x01\x90\x01Player ",0),
Self::Palette(_)=>(b"\x13\x00\x00\x00\x00\x00",0),
Self::PlayerCount=>(b"\x10\x19\x04 \x00\xf4\x01How many players? ",0),
Self::Instructions=>(b"\x19\x04\x80\x00d\x00\x12\x00\x04Press \x12\x00\x08S \x12\x00\x04to start\x19\x04\x80\x002\x00\x12\x00\x08K \x12\x00\x04to change keys",0),
Self::Tab=>(b"Tab",0),
Self::CapsLock=>(b"Caps Lock",0),
Self::ShiftLock=>(b"Shift Lock",0),
Self::Escape=>(b"Escape",0),
Self::Space=>(b"Space",0),
Self::Delete=>(b"Delete",0),
Self::Return=>(b"Return",0),
Self::Copy=>(b"Copy",0),
Self::LeftArrow=>(b"Left Arrow",0),
Self::RightArrow=>(b"Right Arrow",0),
Self::DownArrow=>(b"Down Arrow",0),
Self::UpArrow=>(b"Up Arrow",0),
}
    }
    #[cfg(test)]
    pub fn address(self) -> u16 {
        match self {
            Self::Up => 2780,
            Self::Down => 2793,
            Self::Left => 2808,
            Self::Right => 2823,
            Self::Jump => 2839,
            Self::Shift => 2954,
            Self::Control => 2960,
            Self::Keys => 3064,
            Self::Selection => 2738,
            Self::Pause => 3081,
            Self::Scores => 10559,
            Self::ScoreLine(_) => 10583,
            Self::NameLine(_) => 10590,
            Self::EnterName => 10601,
            Self::GetReady => 10930,
            Self::GameOver => 10900,
            Self::Player => 10953,
            Self::Palette(_) => 11126,
            Self::PlayerCount => 11332,
            Self::Instructions => 11596,
            Self::Tab => 2854,
            Self::CapsLock => 2858,
            Self::ShiftLock => 2868,
            Self::Escape => 2879,
            Self::Space => 2886,
            Self::Delete => 2892,
            Self::Return => 2899,
            Self::Copy => 2906,
            Self::LeftArrow => 2911,
            Self::RightArrow => 2922,
            Self::DownArrow => 2934,
            Self::UpArrow => 2945,
        }
    }
}
pub(super) const PALETTE: [u8; 16] = [0, 3, 5, 2, 3, 3, 3, 3, 6, 6, 6, 6, 3, 3, 3, 3];
pub(super) const DEATH_NOTES: [[u8; 2]; 16] = [
    [33, 4],
    [41, 2],
    [33, 4],
    [25, 2],
    [21, 4],
    [5, 2],
    [13, 4],
    [1, 2],
    [5, 12],
    [5, 1],
    [13, 1],
    [21, 1],
    [25, 1],
    [33, 1],
    [49, 1],
    [53, 1],
];

#[derive(Clone, Copy)]
pub(super) struct SpriteId(u8);

impl SpriteId {
    pub(super) const PLATFORM: Self = Self(1);
    pub(super) const LADDER: Self = Self(2);
    pub(super) const EGG: Self = Self(3);
    pub(super) const GRAIN: Self = Self(4);
    pub(super) const LIFT: Self = Self(5);
    pub(super) const HUD: [Self; 6] = [Self(41), Self(42), Self(43), Self(44), Self(45), Self(46)];
    pub(super) const LIFE: Self = Self(47);
    pub(super) const TITLE: [Self; 10] = [
        Self(48),
        Self(49),
        Self(50),
        Self(48),
        Self(51),
        Self(52),
        Self(53),
        Self(53),
        Self(54),
        Self(54),
    ];
    pub(super) const fn cage(released: bool) -> Self {
        if released { Self(20) } else { Self(19) }
    }
    pub(super) const fn digit(value: u8) -> Self {
        Self(value.wrapping_add(31))
    }
    pub(super) const fn from_code(code: u8) -> Self {
        Self(code)
    }
    #[cfg(test)]
    pub(super) const fn code(self) -> u8 {
        self.0
    }
    pub(super) fn image(self) -> &'static Sprite {
        &SPRITES[usize::from(self.0) - 1]
    }
}
