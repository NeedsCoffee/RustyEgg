use crate::{Key, Session, keymap::SCANS, placement, repaint};
use std::{
    cell::{Cell, RefCell, RefMut},
    ptr::{null, null_mut},
    rc::Rc,
};
use windows_sys::{
    Win32::{
        Foundation::*, Graphics::Gdi::*, System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, w},
};

const SCAN_BITS: usize = 9;
const SCAN_COUNT: usize = 1 << SCAN_BITS;
const VK_F4: usize = 0x73;

struct State {
    session: RefCell<Session>,
    down: [Cell<bool>; SCAN_COUNT],
    open: Cell<bool>,
}

pub(super) enum Title {
    Game,
    LoadKeys,
    LoadScores,
    SaveKeys,
    SaveScores,
    #[cfg(test)]
    Test,
}
impl Title {
    fn wide(self) -> PCWSTR {
        match self {
            Self::Game => w!("RustyEgg"),
            Self::LoadKeys => w!("RustyEgg - Could not load keys"),
            Self::LoadScores => w!("RustyEgg - Could not load scores"),
            Self::SaveKeys => w!("RustyEgg - Could not save keys"),
            Self::SaveScores => w!("RustyEgg - Could not save scores"),
            #[cfg(test)]
            Self::Test => w!("RustyEgg test"),
        }
    }
}

pub struct Window {
    hwnd: HWND,
    state: Rc<State>,
    previous: [bool; SCAN_COUNT],
    pressed: [bool; SCAN_COUNT],
    size: (usize, usize),
}

impl Window {
    #[cfg(test)]
    fn open(session: Session, _: PCWSTR) -> Option<Self> {
        Self::create(session, Title::Test)
    }
    pub(super) fn create(session: Session, title: Title) -> Option<Self> {
        let state = Rc::new(State {
            session: RefCell::new(session),
            down: [const { Cell::new(false) }; SCAN_COUNT],
            open: Cell::new(true),
        });
        // The state has a stable address until WM_NCDESTROY disconnects it.
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = w!("RustyEgg.Native");
            let wc = WNDCLASSW {
                hInstance: instance,
                lpszClassName: class,
                lpfnWndProc: Some(procedure),
                style: CS_HREDRAW | CS_VREDRAW | CS_OWNDC,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                ..Default::default()
            };
            if RegisterClassW(&wc) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
                return None;
            }
            let hwnd = CreateWindowExW(
                0,
                class,
                title.wide(),
                WS_OVERLAPPEDWINDOW,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                crate::display::WIDTH as i32,
                crate::display::HEIGHT as i32,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            if hwnd.is_null() {
                return None;
            }
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, Rc::as_ptr(&state) as isize);
            placement::center_handle(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            Some(Self {
                hwnd,
                state,
                previous: [false; SCAN_COUNT],
                pressed: [false; SCAN_COUNT],
                size: (0, 0),
            })
        }
    }
    pub fn session(&self) -> RefMut<'_, Session> {
        self.state.session.borrow_mut()
    }
    pub fn opened(&self) -> bool {
        self.state.open.get()
    }
    pub(super) fn title(&self, text: Title) {
        unsafe {
            SetWindowTextW(self.hwnd, text.wide());
        }
    }
    pub fn down(&self, key: Key) -> bool {
        self.state.down[SCANS[key as usize]].get()
    }
    pub fn pressed(&self, key: Key) -> bool {
        self.pressed[SCANS[key as usize]]
    }
    pub fn present(&mut self, changed: bool) {
        let size = client(self.hwnd);
        let session = self.state.session.borrow();
        if size != self.size || changed {
            let partial = size == self.size
                && session
                    .display
                    .repaint(size)
                    .is_some_and(|frame| repaint::bands(self.hwnd, frame));
            if !partial {
                unsafe {
                    InvalidateRect(self.hwnd, null(), 0);
                }
            }
            self.size = size;
        }
        drop(session);
        // minifb updates key edges before pumping the next batch of messages.
        for &i in SCANS {
            let down = self.state.down[i].get();
            self.pressed[i] = down && !self.previous[i];
            self.previous[i] = down;
        }
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        if self.opened() {
            unsafe {
                SetWindowLongPtrW(self.hwnd, GWLP_USERDATA, 0);
                DestroyWindow(self.hwnd);
            }
        }
    }
}

fn client(hwnd: HWND) -> (usize, usize) {
    let mut r = RECT::default();
    unsafe {
        GetClientRect(hwnd, &mut r);
    }
    (r.right as usize, r.bottom as usize)
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // Only this GUI thread owns the window. Win32 may re-enter during a resize.
    unsafe {
        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const State;
        if let Some(state) = ptr.as_ref() {
            match msg {
                WM_NCDESTROY => {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                    state.open.set(false);
                }
                WM_KEYDOWN | WM_KEYUP | WM_SYSKEYDOWN | WM_SYSKEYUP => {
                    let scan = (l as usize >> 16) & (SCAN_COUNT - 1);
                    state.down[scan].set(msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN);
                    // Let DefWindowProc handle Alt+F4.
                    if msg != WM_SYSKEYDOWN || w != VK_F4 {
                        return 0;
                    }
                }
                WM_PAINT => {
                    let mut paint = PAINTSTRUCT::default();
                    let dc = BeginPaint(hwnd, &mut paint);
                    if let Ok(session) = state.session.try_borrow() {
                        draw(dc, client(hwnd), &session);
                    }
                    EndPaint(hwnd, &paint);
                    return 0;
                }
                _ => {}
            }
        }
        DefWindowProcW(hwnd, msg, w, l)
    }
}

fn draw(dc: HDC, size: (usize, usize), session: &Session) {
    let (w, h) = (size.0 as i32, size.1 as i32);
    if w == 0 || h == 0 {
        return;
    }
    let (frame, sw, sh) = match session.display.compact_frame(size) {
        Some(p) => (
            p,
            crate::display::COMPACT_WIDTH as i32,
            crate::display::COMPACT_HEIGHT as i32,
        ),
        None => (
            session.pixels.as_slice(),
            crate::display::WIDTH as i32,
            crate::display::HEIGHT as i32,
        ),
    };
    let dw = w.min((h as f32 * 1.25) as i32);
    let dh = h.min((w as f32 / 1.25) as i32);
    // Match the portable Windows backend's explicit RGB channel masks.
    #[repr(C)]
    struct RgbBitmap {
        header: BITMAPINFOHEADER,
        masks: [u32; 3],
    }
    let info = RgbBitmap {
        header: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: sw,
            biHeight: -sh,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_BITFIELDS,
            ..Default::default()
        },
        masks: [0xff0000, 0xff00, 0xff],
    };
    unsafe {
        // Clear only the margins so resizing never blanks the game image.
        let (x, y) = ((w - dw) / 2, (h - dh) / 2);
        if dw != w {
            PatBlt(dc, 0, 0, x, h, BLACKNESS);
            PatBlt(dc, x + dw, 0, w - dw - x, h, BLACKNESS);
        } else if dh != h {
            PatBlt(dc, 0, 0, w, y, BLACKNESS);
            PatBlt(dc, 0, y + dh, w, h - dh - y, BLACKNESS);
        }
        StretchDIBits(
            dc,
            x,
            y,
            dw,
            dh,
            0,
            0,
            sw,
            sh,
            frame.as_ptr().cast(),
            (&raw const info).cast(),
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Game, display::Display};
    #[test]
    fn keyboard_resize_expose_and_close() {
        placement::enable_dpi_awareness();
        let mut session = Session::new(Game::desktop());
        session.display = Display::desktop();
        session.pixels.fill(0x123456);
        let mut win = Window::open(session, w!("RustyEgg test")).unwrap();
        let hwnd = win.hwnd;
        win.present(true);
        unsafe {
            PostMessageW(hwnd, WM_KEYDOWN, 0x41, 0x1e << 16);
            win.present(false);
            assert!(win.down(Key::A));
            assert!(!win.pressed(Key::A));
            win.present(false);
            assert!(win.pressed(Key::A));
            win.present(false);
            assert!(!win.pressed(Key::A));
            PostMessageW(hwnd, WM_KEYUP, 0x41, 0x1e << 16);
            PostMessageW(hwnd, WM_KEYDOWN, 0x25, 0x14b << 16);
            win.present(false);
            assert!(!win.down(Key::A));
            assert!(win.down(Key::Left));
            SetWindowPos(hwnd, null_mut(), 0, 0, 741, 481, SWP_NOMOVE | SWP_NOZORDER);
            win.present(false);
            let (w, h) = client(hwnd);
            assert_eq!(win.size, (w, h));
            assert!(w > h * 5 / 4);
            InvalidateRect(hwnd, null(), 0);
            win.present(false);
            let dc = GetDC(hwnd);
            let pixel = GetPixel(dc, w as i32 / 2, h as i32 / 2);
            let border = GetPixel(dc, 0, h as i32 / 2);
            ReleaseDC(hwnd, dc);
            assert_eq!(pixel, 0x563412);
            assert_eq!(border, 0);
            PostMessageW(hwnd, WM_CLOSE, 0, 0);
            win.present(false);
            assert!(!win.opened());
        }
    }
}
