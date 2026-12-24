#![allow(non_snake_case)]
// Minimal Windows x64 bindings. All strings crossing the boundary use UTF-16.
use std::mem::size_of;
pub type H = isize;
pub type Callback = unsafe extern "system" fn(H, u32, usize, isize) -> isize;
pub type Hook = unsafe extern "system" fn(i32, usize, isize) -> isize;
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub fn resource(i: usize) -> *const u16 {
    i as *const u16
}
pub fn fill(dest: &mut [u16], s: &str) {
    for (d, x) in dest.iter_mut().zip(s.encode_utf16()) {
        *d = x;
    }
    dest[dest.len() - 1] = 0;
}
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Default, Clone, Copy, Debug)]
pub struct Rect {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self {
            l: x,
            t: y,
            r: x + w,
            b: y + h,
        }
    }
    pub fn width(self) -> i32 {
        self.r - self.l
    }
    pub fn height(self) -> i32 {
        self.b - self.t
    }
}
#[repr(C)]
#[derive(Default)]
pub struct Msg {
    pub hwnd: H,
    pub msg: u32,
    pub wp: usize,
    pub lp: isize,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}
#[repr(C)]
pub struct WndClass {
    pub style: u32,
    pub proc: Callback,
    pub cls_extra: i32,
    pub wnd_extra: i32,
    pub instance: H,
    pub icon: H,
    pub cursor: H,
    pub bg: H,
    pub menu: *const u16,
    pub name: *const u16,
}
#[repr(C)]
#[derive(Default)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub rect: Rect,
    pub restore: i32,
    pub update: i32,
    pub pad: [u8; 32],
}
#[repr(C)]
pub struct DrawItem {
    pub kind: u32,
    pub id: u32,
    pub item: u32,
    pub action: u32,
    pub state: u32,
    pub hwnd: H,
    pub dc: H,
    pub rect: Rect,
    pub data: usize,
}
#[repr(C)]
pub struct Tray {
    pub size: u32,
    pub hwnd: H,
    pub id: u32,
    pub flags: u32,
    pub msg: u32,
    pub icon: H,
    pub tip: [u16; 128],
    pub state: u32,
    pub mask: u32,
    pub info: [u16; 256],
    pub timeout: u32,
    pub title: [u16; 64],
    pub info_flags: u32,
    pub guid: [u32; 4],
    pub balloon: H,
}
#[repr(C)]
#[derive(Default)]
pub struct GuiInfo {
    pub size: u32,
    pub flags: u32,
    pub active: H,
    pub focus: H,
    pub capture: H,
    pub menu: H,
    pub drag: H,
    pub caret: H,
    pub rc: Rect,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Input {
    ty: u32,
    alignment: u32,
    key: u16,
    scan: u16,
    flags: u32,
    time: u32,
    pad: u32,
    extra: usize,
    unused: u64,
}
impl Input {
    pub const fn key(key: u16, scan: u16, up: bool) -> Self {
        Self {
            ty: 1,
            alignment: 0,
            key,
            scan,
            flags: if up { 2 } else { 0 },
            time: 0,
            pad: 0,
            extra: 0,
            unused: 0,
        }
    }
    pub const fn physical(scan: u16, extended: bool, up: bool, tag: usize) -> Self {
        let mut input = Self::key(0, scan, up);
        input.flags |= 8 | (extended as u32); // KEYEVENTF_SCANCODE, optionally E0
        input.extra = tag;
        input
    }
}
const _: () = assert!(
    size_of::<Tray>() == 976
        && size_of::<GuiInfo>() == 72
        && size_of::<Input>() == 40
        && size_of::<Msg>() == 48
        && size_of::<Paint>() == 72
);
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(n: *const u16) -> H;
    pub fn CreateEventW(sa: usize, manual: i32, state: i32, name: *const u16) -> H;
    pub fn GetLastError() -> u32;
    pub fn CloseHandle(h: H) -> i32;
    pub fn GetTickCount64() -> u64;
    pub fn GetLocaleInfoW(locale: u32, what: u32, out: *mut u16, count: i32) -> i32;
    pub fn GetCurrentThreadId() -> u32;
}
#[link(name = "shell32")]
extern "system" {
    pub fn Shell_NotifyIconW(op: u32, d: *const Tray) -> i32;
}
#[link(name = "user32")]
extern "system" {
    pub fn RegisterClassW(cls: *const WndClass) -> u16;
    pub fn RegisterWindowMessageW(s: *const u16) -> u32;
    pub fn FindWindowW(name: *const u16, title: *const u16) -> H;
    pub fn CreateWindowExW(
        ex: u32,
        class: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        module: H,
        data: usize,
    ) -> H;
    pub fn DestroyWindow(w: H) -> i32;
    pub fn ShowWindow(w: H, cmd: i32) -> i32;
    pub fn UpdateWindow(w: H) -> i32;
    pub fn IsWindowVisible(w: H) -> i32;
    pub fn SetForegroundWindow(w: H) -> i32;
    pub fn SetFocus(w: H) -> H;
    pub fn GetFocus() -> H;
    pub fn EnableWindow(w: H, enable: i32) -> i32;
    pub fn GetDlgItem(w: H, id: i32) -> H;
    pub fn IsDialogMessageW(w: H, msg: *mut Msg) -> i32;
    pub fn GetMessageW(msg: *mut Msg, w: H, min: u32, max: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn DefWindowProcW(w: H, m: u32, wp: usize, lp: isize) -> isize;
    pub fn SendMessageW(w: H, m: u32, wp: usize, lp: isize) -> isize;
    pub fn PostMessageW(w: H, m: u32, wp: usize, lp: isize) -> i32;
    pub fn SetWindowTextW(w: H, text: *const u16) -> i32;
    pub fn GetWindowTextLengthW(w: H) -> i32;
    pub fn SetWindowLongPtrW(w: H, index: i32, data: isize) -> isize;
    pub fn SetWindowPos(w: H, after: H, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    pub fn MessageBoxW(w: H, t: *const u16, title: *const u16, flags: u32) -> i32;
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn LoadCursorW(module: H, name: *const u16) -> H;
    pub fn LoadImageW(module: H, name: *const u16, kind: u32, x: i32, y: i32, flags: u32) -> H;
    pub fn SetCursor(cursor: H) -> H;
    pub fn GetWindowRect(w: H, r: *mut Rect) -> i32;
    pub fn AdjustWindowRectEx(r: *mut Rect, style: u32, menu: i32, ex: u32) -> i32;
    pub fn GetDpiForSystem() -> u32;
    pub fn SystemParametersInfoW(action: u32, param: u32, out: usize, flags: u32) -> i32;
    pub fn CreatePopupMenu() -> H;
    pub fn DestroyMenu(menu: H) -> i32;
    pub fn AppendMenuW(menu: H, flags: u32, id: usize, text: *const u16) -> i32;
    pub fn TrackPopupMenu(
        menu: H,
        flags: u32,
        x: i32,
        y: i32,
        reserved: i32,
        w: H,
        rc: usize,
    ) -> i32;
    pub fn SetTimer(w: H, id: usize, ms: u32, callback: usize) -> usize;
    pub fn KillTimer(w: H, id: usize) -> i32;
    pub fn BeginPaint(w: H, ps: *mut Paint) -> H;
    pub fn EndPaint(w: H, ps: *const Paint) -> i32;
    pub fn InvalidateRect(w: H, r: *const Rect, erase: i32) -> i32;
    pub fn FillRect(dc: H, r: *const Rect, brush: H) -> i32;
    pub fn DrawTextW(dc: H, s: *const u16, n: i32, rc: *mut Rect, format: u32) -> i32;
    pub fn DrawIconEx(
        dc: H,
        x: i32,
        y: i32,
        icon: H,
        cx: i32,
        cy: i32,
        step: u32,
        bg: H,
        flags: u32,
    ) -> i32;
    pub fn GetWindowThreadProcessId(w: H, pid: usize) -> u32;
    pub fn GetThreadDesktop(id: u32) -> H;
    pub fn GetUserObjectInformationW(
        obj: H,
        index: i32,
        data: *mut u16,
        len: u32,
        needed: *mut u32,
    ) -> i32;
    pub fn GetGUIThreadInfo(th: u32, info: *mut GuiInfo) -> i32;
    pub fn GetForegroundWindow() -> H;
    pub fn GetAsyncKeyState(vk: i32) -> i16;
    pub fn GetKeyboardLayout(t: u32) -> H;
    pub fn GetKeyboardLayoutList(n: i32, list: *mut H) -> i32;
    pub fn SetWindowsHookExW(kind: i32, cb: Hook, module: H, t: u32) -> H;
    pub fn UnhookWindowsHookEx(h: H) -> i32;
    pub fn CallNextHookEx(h: H, n: i32, w: usize, l: isize) -> isize;
    pub fn SendInput(n: u32, events: *const Input, len: i32) -> u32;
}
#[link(name = "gdi32")]
extern "system" {
    pub fn SelectObject(dc: H, h: H) -> H;
    pub fn DeleteObject(h: H) -> i32;
    pub fn CreateSolidBrush(color: u32) -> H;
    pub fn GetStockObject(id: i32) -> H;
    pub fn CreatePen(style: i32, width: i32, color: u32) -> H;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        angle: i32,
        orientation: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        op: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        name: *const u16,
    ) -> H;
    pub fn RoundRect(dc: H, l: i32, t: i32, r: i32, b: i32, cx: i32, cy: i32) -> i32;
    pub fn Polyline(dc: H, p: *const Point, n: i32) -> i32;
    pub fn SetBkMode(dc: H, mode: i32) -> i32;
    pub fn SetTextColor(dc: H, color: u32) -> u32;
    pub fn SetBkColor(dc: H, color: u32) -> u32;
}
pub fn desktop_name() -> String {
    let mut s = [0u16; 256];
    let mut bytes = 0;
    unsafe {
        GetUserObjectInformationW(
            GetThreadDesktop(GetCurrentThreadId()),
            2,
            s.as_mut_ptr(),
            512,
            &mut bytes,
        );
    }
    String::from_utf16_lossy(&s[..s.iter().position(|&c| c == 0).unwrap_or(255)])
}
pub fn module() -> H {
    unsafe { GetModuleHandleW(std::ptr::null()) }
}
pub fn invalidate(w: H) {
    if w != 0 {
        unsafe {
            InvalidateRect(w, std::ptr::null(), 0);
        }
    }
}
