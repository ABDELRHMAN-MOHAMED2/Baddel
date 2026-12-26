use crate::keyboard;
use crate::{
    win::*, App, Entry, EDIT, FIRST, HEIGHT, HIDE, LOCALE, MODE_A, MODE_B, MODE_C, PAUSE, QUIT,
    SECOND, STARTUP,
};
const INK: u32 = 0x112f35;
const BG: u32 = 0xf7f9fa;
const WHITE: u32 = 0xffffff;
const SEG: u32 = 0xe6edef;
const LEFT: u32 = 0;
const CENTER: u32 = 1;
const RIGHT: u32 = 2;
const RTL: u32 = 0x20000;
pub fn rgb(c: u32) -> u32 {
    ((c & 255) << 16) | (c & 0xff00) | (c >> 16 & 255)
}
pub fn font(height: i32, weight: i32) -> H {
    unsafe {
        CreateFontW(
            -height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        )
    }
}
struct Canvas<'a> {
    app: &'a App,
    dc: H,
}
impl Canvas<'_> {
    fn s(&self, x: i32) -> i32 {
        self.app.s(x)
    }
    fn rect(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        self.app.rect(x, y, w, h)
    }
    fn fill(&self, r: Rect, color: u32) {
        unsafe {
            let b = CreateSolidBrush(rgb(color));
            FillRect(self.dc, &r, b);
            DeleteObject(b);
        }
    }
    fn round(&self, r: Rect, radius: i32, fill: u32, line: u32) {
        unsafe {
            let b = CreateSolidBrush(rgb(fill));
            let p = CreatePen(0, self.s(1).max(1), rgb(line));
            let old_b = SelectObject(self.dc, b);
            let old_p = SelectObject(self.dc, p);
            let d = self.s(radius * 2);
            let edge = (self.s(1) - 1).max(0);
            RoundRect(self.dc, r.l + edge, r.t + edge, r.r, r.b, d, d);
            SelectObject(self.dc, old_p);
            SelectObject(self.dc, old_b);
            DeleteObject(p);
            DeleteObject(b);
        }
    }
    fn block(&self, r: Rect, radius: i32, color: u32) {
        self.round(r, radius, color, color);
    }
    fn text(&self, r: Rect, text: &str, size: i32, weight: i32, color: u32, flags: u32) {
        let f = font(self.s(size), weight);
        let mut bounds = r;
        unsafe {
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, rgb(color));
            SetBkMode(self.dc, 1);
            DrawTextW(
                self.dc,
                wide(text).as_ptr(),
                -1,
                &mut bounds,
                0x800 | 0x20 | 0x4 | 0x8000 | flags,
            );
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
    }
    fn lines(&self, points: &[(i32, i32)], color: u32) {
        let pts = points
            .iter()
            .map(|&(x, y)| Point {
                x: self.s(x),
                y: self.s(y),
            })
            .collect::<Vec<_>>();
        unsafe {
            let p = CreatePen(0, self.s(2), rgb(color));
            let old = SelectObject(self.dc, p);
            Polyline(self.dc, pts.as_ptr(), pts.len() as i32);
            SelectObject(self.dc, old);
            DeleteObject(p);
        }
    }
    fn cap(&self, x: i32, w: i32, key: &str) {
        self.block(self.rect(x, 114, w, 40), 8, 0xa0c8c1);
        self.block(self.rect(x, 114, w, 36), 8, 0xfafffe);
        self.text(self.rect(x, 114, w, 36), key, 16, 600, 0x103d3c, CENTER);
    }
}

pub fn paint(app: &App, dc: H) {
    let c = Canvas { app, dc };
    let cfg = app.cfg.get();
    let ar = cfg.arabic;
    let align = if ar { RIGHT | RTL } else { LEFT };
    let rtl = if ar { RTL } else { 0 };
    let on = app.enabled.get();
    let held = keyboard::is_held();
    let side = |x: i32, w: i32| if ar { 492 - x - w } else { x };
    c.fill(c.rect(0, 0, 492, HEIGHT), BG);
    let logo = app.image(1, 42);
    unsafe {
        DrawIconEx(
            dc,
            c.s(side(24, 42)),
            c.s(20),
            logo,
            c.s(42),
            c.s(42),
            0,
            0,
            3,
        );
    }
    c.text(
        c.rect(side(76, 92), 19, 92, 43),
        cfg.l("بدّل", "Baddel"),
        26,
        700,
        INK,
        align,
    );
    let state = if !on {
        cfg.l("متوقّف", "Off")
    } else if held {
        cfg.l("مؤقّت", "Held")
    } else {
        cfg.l("شغّال", "On")
    };
    let sw = if ar {
        if on {
            66
        } else {
            78
        }
    } else if held {
        65
    } else {
        54
    };
    let start = side(if ar { 127 } else { 172 }, sw);
    let badge = if on { 0x006b5b } else { 0x43565b };
    c.block(
        c.rect(start, 28, sw, 27),
        14,
        if on { 0xdbf4e9 } else { 0xe6eaeb },
    );
    c.block(
        c.rect(start + if ar { sw - 17 } else { 10 }, 38, 7, 7),
        4,
        badge,
    );
    c.text(
        c.rect(start + if ar { 5 } else { 19 }, 28, sw - 24, 27),
        state,
        13,
        600,
        badge,
        CENTER | rtl,
    );

    c.block(
        c.rect(24, 80, 444, 108),
        17,
        if !on {
            0x43565b
        } else if held {
            0x056c5c
        } else {
            0x103c3f
        },
    );
    let (key, kw) = match cfg.mode {
        1 => ("Caps Lock", 98),
        2 => ("Right Alt", 94),
        _ => ("Alt", 43),
    };
    let width = if cfg.mode == 2 { kw } else { 75 + kw };
    let x = if ar { 43 } else { 449 - width };
    if cfg.mode != 2 {
        c.cap(x, 48, "Ctrl");
        c.text(c.rect(x + 48, 111, 27, 40), "+", 19, 400, 0x67eec1, CENTER);
    }
    c.cap(x + width - kw, kw, key);
    let mut title = cfg.l("اضغط للتبديل", "Hold to switch");
    let mut hint = match cfg.mode {
        1 => cfg.l(
            "استخدم أي زر Ctrl مع Caps Lock.\nسيب أي زر عشان ترجع.",
            "Either Ctrl, in either order.\nRelease either key to return.",
        ),
        2 => cfg.l(
            "سيب زر Alt اليمين عشان ترجع.",
            "Release Right Alt to switch back.",
        ),
        _ => cfg.l(
            "اضغط الزرّين اللي على الشمال.\nسيب أي زر عشان ترجع.",
            "Hold both keys on the left.\nRelease either key to switch back.",
        ),
    };
    if app.paused.get() {
        title = cfg.l("التبديل متوقّف", "Switching paused");
        hint = cfg.l(
            "الكيبورد شغّال باختصاراته العادية.",
            "Your usual shortcuts are available.",
        );
    } else if !cfg.pair.valid() {
        title = cfg.l("محتاج لغتين", "Add a layout");
        hint = cfg.l(
            "ضيف لغة كتابة تانية\nمن إعدادات ويندوز.",
            "Add another keyboard\nin Windows Settings.",
        );
    } else if !on {
        title = cfg.l("تعذّر التشغيل", "Couldn’t start");
        hint = cfg.l(
            "جرّب تشغيل الاختصار تاني.",
            "Try enabling the shortcut again.",
        );
    }
    let tx = if ar { x + width + 10 } else { 43 };
    let tw = 396 - width;
    let top = if hint.contains('\n') { 98 } else { 107 };
    c.text(c.rect(tx, top, tw, 27), title, 19, 600, 0xf9ffff, align);
    for (i, v) in hint.lines().enumerate() {
        c.text(
            c.rect(tx, top + 31 + 20 * i as i32, tw, 21),
            v,
            14,
            400,
            0xb5ece1,
            align,
        );
    }

    c.text(
        c.rect(24, 205, 444, 24),
        cfg.l("اختصار التبديل", "Shortcut"),
        15,
        600,
        INK,
        align,
    );
    c.block(c.rect(24, 236, 444, 49), 12, SEG);
    let note = match cfg.mode {
        1 => cfg.l(
            "لو ضغطت Caps Lock لوحده، هيتفعّل لما تسيبه.",
            "Tap Caps Lock alone to toggle it on release.",
        ),
        2 => cfg.l(
            "الاختيار ده بيستخدم زر Alt اليمين بدل وظيفته العادية.",
            "This takes over Right Alt, including AltGr on some keyboards.",
        ),
        _ => cfg.l(
            "لو بتستخدم اختصارات Ctrl + Alt، اختار بديل من فوق.",
            "If you use Ctrl + Alt shortcuts, choose another option above.",
        ),
    };
    c.text(c.rect(25, 290, 442, 22), note, 13, 400, 0x526c72, align);
    c.text(
        c.rect(24, 325, 444, 23),
        cfg.l("لغات الكتابة", "Keyboard layouts"),
        15,
        600,
        INK,
        align,
    );
    c.lines(&[(237, 374), (254, 374), (249, 369)], 0x14786f);
    c.lines(&[(255, 380), (238, 380), (243, 385)], 0x14786f);
    c.text(
        c.rect(side(24, 200), 416, 200, 24),
        cfg.l("جرّب هنا", "Try it here"),
        15,
        600,
        INK,
        align,
    );
    let hkl = unsafe { GetKeyboardLayout(0) };
    let lang = cfg.name(hkl);
    let text_align = if ar { LEFT } else { RIGHT };
    c.text(
        c.rect(side(242, 226), 416, 226, 24),
        &lang,
        13,
        600,
        0x057063,
        text_align | if ar && hkl & 1023 == 1 { RTL } else { 0 },
    );
    let active = unsafe { GetFocus() } == app.child(EDIT);
    c.round(
        c.rect(24, 448, 444, 62),
        10,
        WHITE,
        if active { 0x148777 } else { 0xcddadc },
    );
    c.fill(c.rect(24, 584, 444, 1), 0xdde6e8);
}

pub fn button(app: &App, di: &DrawItem) {
    let c = Canvas { app, dc: di.dc };
    let cfg = app.cfg.get();
    let r = di.rect;
    let id = di.id as i32;
    let focus = di.state & 0x10 != 0;
    let pressed = di.state & 1 != 0;
    let is_mode = (MODE_A..=MODE_C).contains(&id);
    let sel = is_mode && id - MODE_A == cfg.mode as i32;
    c.fill(r, if is_mode { SEG } else { BG });
    if id == STARTUP {
        let ar = cfg.arabic;
        let align = if ar { RIGHT | RTL } else { LEFT };
        let on = app.startup.get() == Entry::ThisCopy;
        let x = if ar { 0 } else { 400 };
        let tx = if ar { 55 } else { 0 };
        let note = match app.startup.get() {
            Entry::OtherCopy => cfg.l(
                "فعّل عشان تستخدم النسخة دي بدل القديمة.",
                "Turn on to use this copy instead of the old one.",
            ),
            Entry::Unavailable => cfg.l(
                "راجع تطبيقات بدء التشغيل في ويندوز.",
                "Check Startup Apps in Windows Settings.",
            ),
            _ => cfg.l(
                "يبدأ جنب الساعة عند تسجيل الدخول.",
                "Start in the tray when you sign in.",
            ),
        };
        c.text(
            c.rect(tx, 1, 389, 23),
            &app.caption(id),
            15,
            600,
            INK,
            align,
        );
        c.text(c.rect(tx, 24, 389, 21), note, 13, 400, 0x526c72, align);
        let track = if on { 0x087562 } else { 0x778d92 };
        if focus || pressed {
            c.round(c.rect(x, 7, 44, 32), 16, BG, 0x0b8273);
        }
        c.block(c.rect(x + 3, 12, 38, 22), 11, track);
        c.block(
            c.rect(x + if on ^ ar { 22 } else { 6 }, 15, 16, 16),
            8,
            WHITE,
        );
        return;
    }
    let (mut bg, mut border, fg) = match id {
        MODE_A | MODE_B | MODE_C if sel => (WHITE, 0x078475, 0x006557),
        MODE_A | MODE_B | MODE_C => (SEG, SEG, 0x415d63),
        FIRST | SECOND => (WHITE, 0xccd9dc, INK),
        HIDE => (0x096d60, 0x096d60, WHITE),
        PAUSE => (WHITE, 0xd5e1e3, 0x22474c),
        LOCALE => (WHITE, 0xdce5e7, 0x22474c),
        _ => (BG, BG, 0x22474c),
    };
    if focus {
        border = 0x129984;
    }
    if pressed {
        bg = if id == HIDE { 0x06584e } else { 0xd9f2ec };
    }
    c.round(r, if is_mode { 9 } else { 10 }, bg, border);
    let caption = app.caption(id);
    if id == FIRST || id == SECOND {
        let rtl = caption
            .chars()
            .next()
            .is_some_and(|ch| matches!(ch, '\u{0600}'..='\u{06ff}'));
        c.text(
            Rect {
                l: c.s(13),
                r: r.r - c.s(32),
                ..r
            },
            &caption,
            14,
            400,
            fg,
            if rtl { RTL } else { LEFT },
        );
        c.lines(&[(176, 20), (181, 25), (186, 20)], 0x395d61);
    } else {
        c.text(r, &caption, if is_mode { 13 } else { 14 }, 600, fg, CENTER);
    }
}
pub fn control_rect(app: &App, id: i32) -> Rect {
    let ar = app.cfg.get().arabic;
    match id {
        LOCALE => app.rect(if ar { 24 } else { 401 }, 24, if ar { 73 } else { 67 }, 34),
        MODE_A | MODE_B | MODE_C => app.rect(28 + (id - MODE_A) * 145, 240, 145, 41),
        FIRST => app.rect(24, 355, 202, 44),
        SECOND => app.rect(266, 355, 202, 44),
        EDIT => app.rect(37, 466, 418, 28),
        STARTUP => app.rect(24, 523, 444, 47),
        HIDE => {
            if ar {
                app.rect(335, 602, 133, 42)
            } else {
                app.rect(25, 602, 109, 42)
            }
        }
        PAUSE => {
            if ar {
                app.rect(220, 602, 105, 42)
            } else {
                app.rect(144, 602, if app.enabled.get() { 70 } else { 86 }, 42)
            }
        }
        QUIT => app.rect(if ar { 24 } else { 412 }, 602, 56, 42),
        _ => Rect::default(),
    }
}
