//! GDI fast path for stable client sizes. Callers retain the complete frame for resize and expose.

use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetDC, HDC, ReleaseDC, SRCCOPY, StretchDIBits,
};
#[cfg(test)]
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject,
};

// Keep the full compact frame available for expose paints. Only bypass
// full submission when the client and source dimensions are unchanged.
/// Return false when a full repaint is cheaper or any band fails.
pub fn bands(
    hwnd: windows_sys::Win32::Foundation::HWND,
    crate::display::Repaint { frame, width, mask }: crate::display::Repaint<'_>,
) -> bool {
    if mask.count_ones() >= 20 {
        return false;
    }
    // SAFETY: Borrow the window DC on its UI thread and release it with the same HWND.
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

/// Coalesce adjacent set bits into (first band, band count) pairs.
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

/// Stretch contiguous eight-row strips from a complete compact frame.
fn paint(dc: HDC, frame: &[u32], width: usize, mask: u32) -> bool {
    const BAND: usize = crate::display::COMPACT_WIDTH * rustyegg::game::BAND_HEIGHT;
    let Ok(width) = i32::try_from(width) else {
        return false;
    };
    let source_width = i32::try_from(crate::display::COMPACT_WIDTH).unwrap();
    let mut info = BITMAPINFO::default();
    let header = &mut info.bmiHeader;
    header.biSize = u32::try_from(size_of::<BITMAPINFOHEADER>()).unwrap();
    header.biPlanes = 1;
    header.biBitCount = 32;
    header.biWidth = source_width;
    let scale = width / i32::try_from(rustyegg::game::LOGICAL_WIDTH).unwrap();
    for (first, count) in band_runs(mask) {
        info.bmiHeader.biHeight = -(count.cast_signed()) * 8;
        // Eight source rows map to exactly four scale units, even at odd scales.

        let rows = &frame[first as usize * BAND..(first + count) as usize * BAND];
        // SAFETY: The checked slice holds exactly the top-down 32-bit rows described by info.
        let copied = unsafe {
            StretchDIBits(
                dc,
                0,
                first.cast_signed() * 4 * scale,
                width,
                count.cast_signed() * 4 * scale,
                0,
                0,
                source_width,
                count.cast_signed() * 8,
                rows.as_ptr().cast(),
                &raw const info,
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
        // SAFETY: The live 32-bit DIB supplies width * height aligned pixels. Flush GDI before CPU access
        // and restore the previous selection before deleting the surface.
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
