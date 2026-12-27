use windows_sys::Win32::Graphics::Gdi::*;

// Keep the full compact frame available for expose paints. Only bypass
// full submission when the client and source dimensions are unchanged.
pub fn bands(
    hwnd: windows_sys::Win32::Foundation::HWND,
    crate::display::Repaint { frame, width, mask }: crate::display::Repaint<'_>,
) -> bool {
    if mask.count_ones() >= 20 {
        return false;
    }
    unsafe {
        let dc = GetDC(hwnd);
        if dc.is_null() {
            return false;
        }
        let ok = paint(dc, frame, width, mask);
        ReleaseDC(hwnd, dc);
        ok
    }
}

fn band_runs(mut mask: u32) -> impl Iterator<Item = (u32, u32)> {
    std::iter::from_fn(move || {
        if mask == 0 {
            return None;
        }
        let first = mask.trailing_zeros();
        let count = (mask >> first).trailing_ones();
        mask &= u32::MAX.checked_shl(first + count).unwrap_or(0);
        Some((first, count))
    })
}

fn paint(dc: HDC, frame: &[u32], width: usize, mask: u32) -> bool {
    let mut info = BITMAPINFO::default();
    let header = &mut info.bmiHeader;
    header.biSize = size_of::<BITMAPINFOHEADER>() as u32;
    header.biPlanes = 1;
    header.biBitCount = 32;
    header.biWidth = crate::display::COMPACT_WIDTH as i32;
    let scale = width as i32 / rustyegg::game::LOGICAL_WIDTH as i32;
    for (first, count) in band_runs(mask) {
        info.bmiHeader.biHeight = -(count as i32) * 8;
        // Eight source rows map to exactly four scale units, even at odd scales.
        const BAND: usize = crate::display::COMPACT_WIDTH * rustyegg::game::BAND_HEIGHT;
        let rows = &frame[first as usize * BAND..(first + count) as usize * BAND];
        let copied = unsafe {
            StretchDIBits(
                dc,
                0,
                first as i32 * 4 * scale,
                width as i32,
                count as i32 * 4 * scale,
                0,
                0,
                crate::display::COMPACT_WIDTH as i32,
                count as i32 * 8,
                rows.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            )
        };
        if copied <= 0 {
            return false;
        }
    }
    true
}

#[test]
fn separate_bands_match_full_gdi_paint() {
    let frame: Vec<u32> = (0..320u32 * 256).map(|i| i / 2).collect();
    for scale in 4..=12 {
        let width = 160 * scale;
        let height = 128 * scale;
        let mut bitmap = BITMAPINFO::default();
        let header = &mut bitmap.bmiHeader;
        header.biSize = size_of::<BITMAPINFOHEADER>() as u32;
        header.biPlanes = 1;
        header.biBitCount = 32;
        header.biWidth = width as i32;
        header.biHeight = -(height as i32);
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            assert!(!dc.is_null());
            let mut bits = std::ptr::null_mut();
            let surface = CreateDIBSection(
                dc,
                &bitmap,
                DIB_RGB_COLORS,
                &mut bits,
                std::ptr::null_mut(),
                0,
            );
            assert!(!surface.is_null());
            let old = SelectObject(dc, surface);
            assert!(paint(dc, &frame, width, u32::MAX));
            GdiFlush();
            let expected = std::slice::from_raw_parts(bits.cast::<u32>(), width * height).to_vec();
            assert_ne!(expected[0], expected[width * height - 1]);
            std::ptr::write_bytes(bits.cast::<u32>(), 0xff, width * height);
            let mask = 0x819c_5555;
            assert!(paint(dc, &frame, width, mask));
            assert!(paint(dc, &frame, width, !mask));
            GdiFlush();
            let actual = std::slice::from_raw_parts(bits.cast::<u32>(), width * height);
            assert!(actual == expected, "GDI scale {scale}");
            SelectObject(dc, old);
            DeleteObject(surface);
            DeleteDC(dc);
        }
    }
}
