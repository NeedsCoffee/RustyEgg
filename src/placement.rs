//! Both Windows backends share DPI-aware initial placement and icon selection.

use windows_sys::Win32::{
    Foundation::RECT,
    Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    UI::{
        HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow, GetSystemMetricsForDpi,
            SetProcessDpiAwarenessContext,
        },
        WindowsAndMessaging::{
            GetClientRect, GetWindowRect, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_SHARED, LoadImageW,
            SM_CXICON, SM_CXSMICON, SWP_NOACTIVATE, SWP_NOZORDER, SendMessageW, SetWindowPos,
            WM_SETICON,
        },
    },
};

/// Request physical pixels before creating any windows.
pub fn enable_dpi_awareness() {
    // Must precede creation of the first HWND.
    // SAFETY: The predefined context is a Win32 constant requiring no user storage.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

/// Fit a centred 5:4 client plus non-client borders in the monitor work area.
fn bounds(work: RECT, dpi: u32, frame: (i32, i32)) -> (i32, i32, i32, i32) {
    let w = work.right - work.left;
    let h = work.bottom - work.top;
    let unit = (128 * dpi.cast_signed() / 96)
        .min((w - frame.0) / 5)
        .min((h - frame.1) / 4)
        .max(1);
    let width = unit * 5 + frame.0;
    let height = unit * 4 + frame.1;
    (
        work.left + (w - width) / 2,
        work.top + (h - height) / 2,
        width,
        height,
    )
}

/// Initialise minifb resize handling before changing the outer rectangle.
#[cfg(not(native_windows))]
pub fn center(window: &mut minifb::Window) {
    // minifb registers its WM_SIZE handler on the first update.
    window.update();
    center_handle(window.get_window_handle());
}

/// Install shared icons and size a borrowed HWND on its nearest monitor.
pub fn center_handle(hwnd: windows_sys::Win32::Foundation::HWND) {
    // The borrowed window owns the handle for the duration of these calls.
    // SAFETY: The caller retains the HWND. Monitor and rectangle outputs point to live local records.
    unsafe {
        // The executable icon is resource 1. Windows owns the shared handles.
        let instance =
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(std::ptr::null());
        for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let size = GetSystemMetricsForDpi(metric, GetDpiForWindow(hwnd));
            let icon = LoadImageW(
                instance,
                std::ptr::without_provenance(1),
                IMAGE_ICON,
                size,
                size,
                LR_SHARED,
            );
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, kind as usize, icon as isize);
            }
        }
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).unwrap(),
            ..Default::default()
        };
        let mut outer = RECT::default();
        let mut client = RECT::default();
        if GetMonitorInfoW(monitor, &raw mut info) == 0
            || GetWindowRect(hwnd, &raw mut outer) == 0
            || GetClientRect(hwnd, &raw mut client) == 0
        {
            return;
        }
        let frame = (
            outer.right - outer.left - client.right,
            outer.bottom - outer.top - client.bottom,
        );
        let (x, y, w, h) = bounds(info.rcWork, GetDpiForWindow(hwnd), frame);
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            x,
            y,
            w,
            h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(not(native_windows))]
#[test]
fn skipped_intro_uses_full_client_area_on_first_frame() {
    enable_dpi_awareness();
    let options = minifb::WindowOptions {
        resize: true,
        scale_mode: minifb::ScaleMode::AspectRatioStretch,
        ..Default::default()
    };
    // Force a startup resize even on a 100% DPI monitor.
    let mut window = minifb::Window::new("Startup resize test", 320, 256, options).unwrap();
    center(&mut window);
    let mut pixels = vec![0; 640 * 512];
    crate::intro::Intro::new().skip(&mut pixels);
    window.update_with_buffer(&pixels, 640, 512).unwrap();
    let mut client = RECT::default();
    assert_ne!(
        // SAFETY: The test window owns the handle and client can receive one RECT.
        unsafe { GetClientRect(window.get_window_handle(), &mut client) },
        0
    );
    assert_eq!(
        window.get_size(),
        (client.right as usize, client.bottom as usize)
    );
}

#[test]
fn centered_client_scales_and_fits_work_area() {
    let work = RECT {
        left: -1920,
        top: 40,
        right: 0,
        bottom: 1080,
    };
    assert_eq!(bounds(work, 144, (16, 40)), (-1448, 156, 976, 808));
    assert_eq!(bounds(work, 192, (16, 40)), (-1593, 40, 1266, 1040));
}
