#![cfg_attr(not(test), windows_subsystem = "windows")]
mod draw;
mod keyboard;
mod settings;
mod startup;
mod win;
use settings::Config;
use startup::Entry;
use std::cell::{Cell, OnceCell};
use std::mem::size_of;
use std::ptr::null;
use win::*;

const LOCALE: i32 = 10;
const MODE_A: i32 = 11;
const MODE_B: i32 = 12;
const MODE_C: i32 = 13;
const FIRST: i32 = 14;
const SECOND: i32 = 15;
const EDIT: i32 = 16;
const HIDE: i32 = 17;
const PAUSE: i32 = 18;
const QUIT: i32 = 19;
const STARTUP: i32 = 20;
const HEIGHT: i32 = 666;
const TRAY: u32 = 0x8002;
const OPEN: u32 = 0x8003;
const HIDE_NOW: u32 = 0x8004;
const RELOAD: u32 = 0x8005;
const CLASS: &str = "BaddelRustV2";
const STYLE: u32 = 0x02ca0000; // clip children, caption, system menu and minimize
const TITLE: &str = "Baddel  ·  بدّل";
const MODES: [&str; 3] = ["Ctrl + Alt", "Ctrl + Caps Lock", "Right Alt"];
thread_local! {static APP:OnceCell<App>=const {OnceCell::new()};}

fn alert(w: H, s: &str) {
    unsafe {
        MessageBoxW(w, wide(s).as_ptr(), wide(TITLE).as_ptr(), 0x30);
    }
}
fn image(id: usize, px: i32) -> H {
    unsafe { LoadImageW(module(), resource(id), 1, px, px, 0x8000) }
}
fn app_menu(w: H, x: i32, y: i32, items: &[(usize, String)], selected: usize, ar: bool) -> i32 {
    unsafe {
        let menu = CreatePopupMenu();
        if menu == 0 {
            return 0;
        }
        for (id, name) in items {
            let flags = if *id == 0 {
                0x800
            } else if *id == selected {
                8
            } else {
                0
            };
            AppendMenuW(menu, flags, *id, wide(name).as_ptr());
        }
        SetForegroundWindow(w);
        let result = TrackPopupMenu(menu, 0x102 | if ar { 0x8000 | 8 } else { 0 }, x, y, 0, w, 0);
        DestroyMenu(menu);
        PostMessageW(w, 0, 0, 0);
        result
    }
}

struct App {
    window: H,
    dpi: i32,
    cfg: Cell<Config>,
    paused: Cell<bool>,
    enabled: Cell<bool>,
    edit_font: H,
    cue_font: H,
    taskbar_created: u32,
    tip: Cell<bool>,
    warned: Cell<bool>,
    tray_ok: Cell<bool>,
    startup: Cell<Entry>,
}
impl App {
    fn s(&self, x: i32) -> i32 {
        (x * self.dpi + 48) / 96
    }
    fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect {
            l: self.s(x),
            t: self.s(y),
            r: self.s(x + w),
            b: self.s(y + h),
        }
    }
    fn child(&self, id: i32) -> H {
        unsafe { GetDlgItem(self.window, id) }
    }
    fn image(&self, id: usize, px: i32) -> H {
        image(id, self.s(px))
    }
    fn caption(&self, id: i32) -> String {
        let cfg = self.cfg.get();
        match id {
            LOCALE => cfg.l("English", "العربية"),
            MODE_A | MODE_B | MODE_C => MODES[(id - MODE_A) as usize],
            FIRST | SECOND => {
                return cfg.label(
                    if id == FIRST { cfg.pair.0 } else { cfg.pair.1 },
                    &keyboard::layouts(),
                )
            }
            EDIT => cfg.l(
                "اكتب حرف، واضغط الاختصار واكتب نفس الحرف.",
                "Type a letter, then hold the shortcut and type it again.",
            ),
            HIDE => cfg.l("إخفاء جنب الساعة", "Hide to tray"),
            STARTUP => cfg.l("تشغيل مع ويندوز", "Start with Windows"),
            PAUSE => {
                if self.enabled.get() {
                    cfg.l("إيقاف مؤقت", "Pause")
                } else if self.paused.get() {
                    cfg.l("تشغيل", "Resume")
                } else {
                    cfg.l("حاول تاني", "Retry")
                }
            }
            QUIT => cfg.l("خروج", "Quit"),
            _ => "",
        }
        .to_string()
    }
    fn create_controls(&self) -> bool {
        unsafe {
            for id in (LOCALE..=EDIT).chain([STARTUP, HIDE, PAUSE, QUIT]) {
                let edit = id == EDIT;
                let class = wide(if edit { "Edit" } else { "Button" });
                let style = 0x50010000 | if edit { 0x80 } else { 0x0b };
                let r = draw::control_rect(self, id);
                let ctrl = CreateWindowExW(
                    0,
                    class.as_ptr(),
                    null(),
                    style,
                    r.l,
                    r.t,
                    r.width(),
                    r.height(),
                    self.window,
                    id as H,
                    module(),
                    0,
                );
                if ctrl == 0 {
                    return false;
                }
                if edit {
                    SendMessageW(ctrl, 0x30, self.cue_font as usize, 0);
                    SendMessageW(ctrl, 0xC5, 320, 0);
                }
            }
        }
        true
    }
    fn refresh(&self) {
        let c = self.cfg.get();
        unsafe {
            for id in LOCALE..=STARTUP {
                let h = self.child(id);
                if h == 0 {
                    continue;
                }
                let text = wide(&self.caption(id));
                if id == EDIT {
                    SetWindowLongPtrW(h, -20, if c.arabic { 0x3000 } else { 0 });
                    SendMessageW(h, 0x1501, 1, text.as_ptr() as H);
                } else {
                    if id == STARTUP {
                        self.refresh_startup();
                    } else {
                        SetWindowTextW(h, text.as_ptr());
                    }
                    if id == FIRST || id == SECOND {
                        EnableWindow(h, c.pair.valid() as i32);
                    }
                }
                let r = draw::control_rect(self, id);
                SetWindowPos(h, 0, r.l, r.t, r.width(), r.height(), 0x34);
                invalidate(h);
            }
            invalidate(self.window);
        }
    }
    fn refresh_startup(&self) {
        let state = startup::state();
        self.startup.set(state);
        let cfg = self.cfg.get();
        let status = match state {
            Entry::ThisCopy => cfg.l("مفعّل", "On"),
            Entry::Off => cfg.l("غير مفعّل", "Off"),
            Entry::OtherCopy => cfg.l("نسخة تانية", "Another copy"),
            Entry::Unavailable => cfg.l("غير متاح", "Unavailable"),
        };
        let label = format!("{} · {}", self.caption(STARTUP), status);
        let button = self.child(STARTUP);
        unsafe {
            SetWindowTextW(button, wide(&label).as_ptr());
        }
        invalidate(button);
    }
    fn toggle_startup(&self) {
        let enable = startup::state() != Entry::ThisCopy;
        if !startup::set(enable) {
            alert(self.window, self.cfg.get().l(
                "تعذّر تغيير بدء التشغيل. اتأكد إن الملف في مسار قصير وراجع تطبيقات بدء التشغيل في إعدادات ويندوز.",
                "Could not change startup. Check the file path length and Windows Startup Apps settings.",
            ));
        }
        self.refresh_startup();
    }
    fn configure(&self) {
        let mut cfg = self.cfg.get();
        cfg.pair.check(&keyboard::layouts());
        self.cfg.set(cfg);
        self.enabled.set(keyboard::configure(
            self.window,
            cfg.pair,
            cfg.mode,
            !self.paused.get(),
        ));
        self.refresh();
        self.tray(1, false);
    }
    fn save(&self) {
        let cfg = self.cfg.get();
        if !cfg.save() && !self.warned.replace(true) {
            alert(
                self.window,
                cfg.l(
                    "تعذّر حفظ الإعدادات. التغييرات شغّالة للجلسة دي.",
                    "Settings could not be saved. Changes apply for this session.",
                ),
            );
        }
    }
    fn tray(&self, op: u32, balloon: bool) {
        unsafe {
            let c = self.cfg.get();
            let mut data: Tray = std::mem::zeroed();
            data.size = size_of::<Tray>() as u32;
            data.hwnd = self.window;
            data.id = 1;
            data.flags = 7;
            data.msg = TRAY;
            let on = self.enabled.get();
            data.icon = self.image(if on { 1 } else { 2 }, 16);
            let status = if on {
                c.l("شغّال", "On")
            } else {
                c.l("متوقّف", "Off")
            };
            fill(
                &mut data.tip,
                &format!("Baddel · {} · {}", status, MODES[c.mode as usize]),
            );
            if balloon {
                data.flags |= 16;
                data.timeout = 3000;
                fill(&mut data.title, TITLE);
                fill(
                    &mut data.info,
                    c.l(
                        "اضغط على أيقونة السهمين جنب الساعة عشان تفتح بدّل.",
                        "Click the double-arrow icon near the clock to reopen Baddel.",
                    ),
                );
            }
            let actual = if op == 1 && !self.tray_ok.get() {
                0
            } else {
                op
            };
            let ok = Shell_NotifyIconW(actual, &data) != 0;
            self.tray_ok
                .set(op != 2 && (ok || (actual == 1 && Shell_NotifyIconW(0, &data) != 0)));
        }
    }
    fn open(&self) {
        unsafe {
            ShowWindow(self.window, 9);
            SetForegroundWindow(self.window);
            SetFocus(self.child(EDIT));
            UpdateWindow(self.window);
        }
    }
    fn hide(&self) {
        unsafe {
            let edit = self.child(EDIT);
            SetWindowTextW(edit, wide("").as_ptr());
            SendMessageW(edit, 0xCD, 0, 0); // clear undo buffer
            ShowWindow(self.window, 0);
            if !self.tip.replace(true) {
                self.tray(1, true);
            }
        }
    }
    fn popup(&self) {
        let c = self.cfg.get();
        self.refresh_startup();
        let list = [
            (1, c.l("فتح بدّل", "Open Baddel").into()),
            (2, self.caption(PAUSE)),
            (4, self.caption(STARTUP)),
            (0, String::new()),
            (3, self.caption(QUIT)),
        ];
        let mut p = Point::default();
        unsafe {
            GetCursorPos(&mut p);
        }
        let checked = if self.startup.get() == Entry::ThisCopy {
            4
        } else {
            0
        };
        match app_menu(self.window, p.x, p.y, &list, checked, c.arabic) {
            1 => self.open(),
            2 => self.command(PAUSE),
            3 => self.command(QUIT),
            4 => self.command(STARTUP),
            _ => {}
        }
    }
    fn choose_layout(&self, id: i32) {
        let mut cfg = self.cfg.get();
        let all = keyboard::layouts();
        let mut r = Rect::default();
        unsafe {
            GetWindowRect(self.child(id), &mut r);
        }
        let options = all
            .iter()
            .enumerate()
            .map(|(i, &v)| (i + 1, cfg.label(v, &all)))
            .collect::<Vec<_>>();
        let current = if id == FIRST { cfg.pair.0 } else { cfg.pair.1 };
        let selected = all.iter().position(|&v| v == current).map_or(0, |i| i + 1);
        let action = app_menu(self.window, r.l, r.b, &options, selected, false);
        if action > 0 && action as usize <= all.len() {
            cfg.pair.select(id - FIRST, all[action as usize - 1]);
            self.cfg.set(cfg);
            self.configure();
            self.save();
        }
    }
    fn command(&self, id: i32) {
        let mut cfg = self.cfg.get();
        match id {
            LOCALE => {
                cfg.arabic = !cfg.arabic;
                self.cfg.set(cfg);
                self.refresh();
                self.tray(1, false);
                self.save();
            }
            MODE_A | MODE_B | MODE_C => {
                cfg.mode = (id - MODE_A) as u8;
                self.cfg.set(cfg);
                self.configure();
                self.save();
            }
            FIRST | SECOND => self.choose_layout(id),
            STARTUP => {
                self.toggle_startup();
                return;
            }
            HIDE => {
                self.hide();
                return;
            }
            PAUSE => {
                self.paused.set(self.enabled.get());
                self.configure();
            }
            QUIT => {
                unsafe {
                    DestroyWindow(self.window);
                }
                return;
            }
            _ => return,
        }
        if unsafe { IsWindowVisible(self.window) } != 0 {
            unsafe {
                SetFocus(self.child(EDIT));
            }
        }
    }
    fn event(&self, m: u32, wp: usize, lp: H) -> Option<H> {
        let w = self.window;
        unsafe {
            match m {
                0x000F => {
                    let mut ps = Paint::default();
                    let dc = BeginPaint(w, &mut ps);
                    draw::paint(self, dc);
                    EndPaint(w, &ps);
                }
                0x0318 => {
                    draw::paint(self, wp as H);
                }
                0x0014 => return Some(1),
                0x002B if lp != 0 => {
                    draw::button(self, &*(lp as *const DrawItem));
                    return Some(1);
                }
                0x0133 => {
                    SetTextColor(wp as H, draw::rgb(0x112f35));
                    SetBkColor(wp as H, 0xffffff);
                    return Some(GetStockObject(0));
                }
                0x0020 if wp as H != w && wp as H != self.child(EDIT) => {
                    SetCursor(LoadCursorW(0, resource(32649)));
                    return Some(1);
                }
                0x0111 => {
                    let id = (wp & 0xffff) as i32;
                    let reason = wp >> 16;
                    if id == EDIT {
                        if reason == 0x100 || reason == 0x200 {
                            invalidate(w);
                        }
                        if reason == 0x300 {
                            let edit = self.child(EDIT);
                            let empty = GetWindowTextLengthW(edit) == 0;
                            let font = if empty { self.cue_font } else { self.edit_font };
                            if SendMessageW(edit, 0x31, 0, 0) != font {
                                SendMessageW(edit, 0x30, font as usize, 1);
                            }
                            if !empty {
                                SendMessageW(edit, 0xCD, 0, 0);
                            }
                        }
                    } else if reason == 0 {
                        self.command(id);
                    }
                }
                0x0010 => self.hide(),
                0x0005 if wp == 1 => {
                    PostMessageW(w, HIDE_NOW, 0, 0);
                }
                0x0006 if wp & 0xffff != 0 => {
                    self.refresh_startup();
                    let mut cfg = self.cfg.get();
                    cfg.pair.check(&keyboard::layouts());
                    if cfg.pair.0 != self.cfg.get().pair.0 || cfg.pair.1 != self.cfg.get().pair.1 {
                        PostMessageW(w, RELOAD, 0, 0);
                    }
                    invalidate(w);
                }
                0x0051 => {
                    invalidate(w);
                    return None;
                }
                0x0218 if matches!(wp, 4 | 7 | 18) => {
                    PostMessageW(w, RELOAD, 0, 0);
                    return Some(1);
                }
                0x0011 => {
                    return Some(1);
                }
                0x0016 if wp != 0 => {
                    keyboard::stop();
                    self.tray(2, false);
                }
                0x0002 => {
                    keyboard::stop();
                    self.tray(2, false);
                    DeleteObject(self.edit_font);
                    DeleteObject(self.cue_font);
                    PostQuitMessage(0);
                }
                TRAY => match lp & 0xffff {
                    0x202 | 0x203 | 0x400 | 0x401 => self.open(),
                    0x205 | 0x7b => self.popup(),
                    _ => {}
                },
                OPEN => self.open(),
                HIDE_NOW => self.hide(),
                RELOAD => self.configure(),
                keyboard::STATUS => {
                    if IsWindowVisible(w) != 0 {
                        invalidate(w);
                    }
                }
                0x0113 if wp == keyboard::WATCH => {
                    #[cfg(probe)]
                    {
                        keyboard::watch_test(w);
                    }
                    #[cfg(not(probe))]
                    {
                        keyboard::tick();
                    }
                }
                #[cfg(probe)]
                0x80F0 => {
                    return Some(keyboard::simulate(w, wp as u32, lp != 0) as H);
                }
                #[cfg(probe)]
                0x80F1 => {
                    return Some(keyboard::is_held() as H);
                }
                _ if m == self.taskbar_created && m != 0 => self.tray(0, false),
                _ => return None,
            }
        }
        Some(0)
    }
}

#[link(name = "user32")]
extern "system" {
    fn SetWinEventHook(
        min: u32,
        max: u32,
        module: H,
        callback: unsafe extern "system" fn(H, u32, H, i32, i32, u32, u32),
        process: u32,
        thread: u32,
        flags: u32,
    ) -> H;
    fn UnhookWinEvent(handle: H) -> i32;
}
// A desktop change (lock, unlock, secure desktop) may swallow an outstanding
// release. Reset the chord when returning to the application desktop.
unsafe extern "system" fn desktop_changed(_: H, _: u32, _: H, _: i32, _: i32, _: u32, _: u32) {
    APP.with(|slot| {
        if let Some(app) = slot.get() {
            PostMessageW(app.window, RELOAD, 0, 0);
        }
    });
}
unsafe extern "system" fn window_proc(w: H, m: u32, wp: usize, lp: H) -> H {
    let action = APP
        .try_with(|slot| {
            slot.get()
                .filter(|app| app.window == w)
                .and_then(|app| app.event(m, wp, lp))
        })
        .ok()
        .flatten();
    action.unwrap_or_else(|| DefWindowProcW(w, m, wp, lp))
}

unsafe fn run(at_sign_in: bool) {
    let desktop = desktop_name();
    #[cfg(probe)]
    if !desktop.starts_with("CodexSandboxDesktop-") && !desktop.starts_with("BaddelTest-") {
        return;
    }
    let class = wide(CLASS);
    let instance_name = if desktop.eq_ignore_ascii_case("default") || desktop.is_empty() {
        "Local\\Baddel.Show.72BC09C2".to_owned()
    } else {
        format!("Local\\Baddel.Show.72BC09C2.{}", desktop)
    };
    let event = CreateEventW(0, 0, 0, wide(&instance_name).as_ptr());
    let existing = GetLastError() == 183;
    if existing || event == 0 {
        // A delayed Windows startup launch must not open a second window or
        // bring the user's already-running tray copy to the foreground.
        if at_sign_in {
            if event != 0 {
                CloseHandle(event);
            }
            return;
        }
        let other = FindWindowW(class.as_ptr(), null());
        if other != 0 {
            PostMessageW(other, OPEN, 0, 0);
            SetForegroundWindow(other);
        } else {
            alert(0,"اقفل النسخة القديمة من أيقونة بدّل جنب الساعة باختيار «خروج»، وافتح النسخة الجديدة.\nQuit the other copy of Baddel from the tray first.");
        }
        if event != 0 {
            CloseHandle(event);
        }
        return;
    }
    let mut area = Rect::default();
    if SystemParametersInfoW(48, 0, &mut area as *mut Rect as usize, 0) == 0 {
        area = Rect::new(0, 0, 1024, 768);
    }
    let mut frame = Rect::default();
    AdjustWindowRectEx(&mut frame, STYLE, 0, 0);
    let dpi = (GetDpiForSystem() as i32)
        .min((area.height() - frame.height() - 8) * 96 / HEIGHT)
        .min((area.width() - frame.width() - 8) * 96 / 492)
        .max(68);
    let width = (492 * dpi + 48) / 96 + frame.width();
    let height = (HEIGHT * dpi + 48) / 96 + frame.height();
    let cls = WndClass {
        style: 0,
        proc: window_proc,
        cls_extra: 0,
        wnd_extra: 0,
        instance: module(),
        icon: image(1, 32),
        cursor: LoadCursorW(0, resource(32512)),
        bg: 0,
        menu: null(),
        name: class.as_ptr(),
    };
    RegisterClassW(&cls);
    let w = CreateWindowExW(
        0,
        class.as_ptr(),
        wide(TITLE).as_ptr(),
        STYLE,
        area.l + (area.width() - width) / 2,
        area.t + (area.height() - height) / 2,
        width,
        height,
        0,
        0,
        module(),
        0,
    );
    if w == 0 {
        alert(0, "تعذّر فتح بدّل.\nBaddel could not start.");
        CloseHandle(event);
        return;
    }
    let mut cfg = Config::load();
    cfg.pair.check(&keyboard::layouts());
    let desktop_listener = SetWinEventHook(0x20, 0x20, 0, desktop_changed, 0, 0, 0);
    APP.with(|slot| {
        let app = slot.get_or_init(|| App {
            window: w,
            dpi,
            cfg: Cell::new(cfg),
            paused: Cell::new(false),
            enabled: Cell::new(false),
            edit_font: draw::font((18 * dpi + 48) / 96, 400),
            cue_font: draw::font((14 * dpi + 48) / 96, 400),
            taskbar_created: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            tip: Cell::new(at_sign_in),
            warned: Cell::new(false),
            tray_ok: Cell::new(false),
            startup: Cell::new(Entry::Off),
        });
        if !app.create_controls() {
            alert(w, "تعذّر تحميل الواجهة.\nCould not load controls.");
            DestroyWindow(w);
            return;
        }
        app.configure();
        if !at_sign_in {
            app.open();
        }
    });
    let mut msg = Msg::default();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
        if msg.msg == 0x100 {
            if msg.wp == 27 {
                PostMessageW(w, HIDE_NOW, 0, 0);
                continue;
            }
            if msg.wp == 13 && msg.hwnd != GetDlgItem(w, EDIT) {
                SendMessageW(msg.hwnd, 0xf5, 0, 0);
                continue;
            }
        }
        if msg.msg >= 0x100 && msg.msg <= 0x109 && IsDialogMessageW(w, &mut msg) != 0 {
            continue;
        }
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    if desktop_listener != 0 {
        UnhookWinEvent(desktop_listener);
    }
    CloseHandle(event);
}
fn main() {
    let arg = std::env::args_os().nth(1);
    let arg = arg.as_deref().and_then(|a| a.to_str());
    #[cfg(not(probe))]
    if matches!(arg, Some("--enable-startup" | "--disable-startup")) {
        let ok = startup::set(arg == Some("--enable-startup"));
        std::process::exit(if ok { 0 } else { 1 });
    }
    unsafe {
        run(arg == Some("--startup"));
    }
}
