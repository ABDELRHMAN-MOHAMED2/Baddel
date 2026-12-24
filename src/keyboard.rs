use crate::win::*;
use std::cell::RefCell;
use std::mem::size_of;

pub const CTRL: u32 = 0xA2;
pub const RCTRL: u32 = 0xA3;
const VK_CONTROL: u32 = 0x11;
const OWN_INPUT: usize = 0x42444c21;
pub const ALT: u32 = 0xA4;
pub const RIGHT_ALT: u32 = 0xA5;
pub const CAPS: u32 = 0x14;
pub const STATUS: u32 = 0x8001;
pub const WATCH: usize = 101;

pub fn layouts() -> Vec<H> {
    unsafe {
        let n = GetKeyboardLayoutList(0, std::ptr::null_mut());
        if n <= 0 {
            return Vec::new();
        }
        let mut list = vec![0; n as usize];
        let got = GetKeyboardLayoutList(n, list.as_mut_ptr());
        list.truncate(got.max(0) as usize);
        list.retain(|&x| x != 0);
        list.dedup();
        list
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Pair(pub H, pub H);
impl Pair {
    pub fn check(&mut self, l: &[H]) {
        if !l.contains(&self.0) {
            self.0 = l
                .iter()
                .copied()
                .find(|v| v & 1023 == 9)
                .or(l.first().copied())
                .unwrap_or_default();
        }
        if !l.contains(&self.1) || self.1 == self.0 {
            let lang = if self.0 & 1023 == 9 { 1 } else { 9 };
            self.1 = l
                .iter()
                .copied()
                .find(|v| v & 1023 == lang)
                .or_else(|| l.iter().copied().find(|v| v & 1023 != self.0 & 1023))
                .or_else(|| l.iter().copied().find(|&v| v != self.0))
                .unwrap_or_default();
        }
    }
    pub fn valid(self) -> bool {
        self.0 != 0 && self.1 != 0 && self.0 != self.1
    }
    fn other(self, original: H) -> H {
        if self.0 == original {
            self.1
        } else {
            self.0
        }
    }
    pub fn select(&mut self, index: i32, v: H) {
        if index == 0 {
            if self.1 == v {
                self.1 = self.0;
            }
            self.0 = v;
        } else {
            if self.0 == v {
                self.0 = self.1;
            }
            self.1 = v;
        }
    }
}

#[derive(Default, Copy, Clone)]
struct Target {
    primary: H,
    focus: H,
    thread: u32,
    original: H,
    retries: u8,
}
fn thread(w: H) -> u32 {
    if w == 0 {
        0
    } else {
        unsafe { GetWindowThreadProcessId(w, 0) }
    }
}
impl Target {
    fn find(primary: H) -> Option<Self> {
        let tid = thread(primary);
        if tid == 0 {
            return None;
        }
        let mut info = GuiInfo {
            size: size_of::<GuiInfo>() as u32,
            ..Default::default()
        };
        let focus = if unsafe { GetGUIThreadInfo(tid, &mut info) } != 0 && info.focus != 0 {
            info.focus
        } else {
            primary
        };
        let tid = thread(focus);
        if tid == 0 {
            return None;
        }
        let original = unsafe { GetKeyboardLayout(tid) };
        if original == 0 {
            return None;
        }
        Some(Self {
            primary,
            focus,
            thread: tid,
            original,
            retries: 0,
        })
    }
    fn change(&self, layout: H) -> bool {
        // Post, never wait inside the keyboard callback. Some custom children
        // delegate language changes to their top-level window.
        let post = |h| thread(h) == self.thread && unsafe { PostMessageW(h, 0x50, 0, layout) } != 0;
        let sent = post(self.focus);
        (self.primary != self.focus && post(self.primary)) || sent
    }
}
#[derive(Default)]
struct Session {
    touched: Vec<Target>,
    original: H,
    temporary: H,
    local: bool,
    missed: u8,
    last: Option<(u32, H, H, u64)>,
}
impl Session {
    fn begin(&mut self, owner: H, mut pair: Pair) -> bool {
        let Some(mut t) = Target::find(owner) else {
            return false;
        };
        let now = unsafe { GetTickCount64() };
        if let Some((tid, temp, old, tick)) = self.last {
            // A quick re-press can precede delivery of the queued restoration.
            if tid == t.thread && t.original == temp && now.wrapping_sub(tick) < 140 {
                t.original = old;
            }
        }
        pair.check(&layouts());
        if !pair.valid() {
            return false;
        }
        let alt = pair.other(t.original);
        if !t.change(alt) {
            return false;
        }
        let mut local = 0i32;
        unsafe {
            SystemParametersInfoW(0x104E, 0, (&mut local as *mut i32) as usize, 0);
        }
        self.local = local != 0;
        self.missed = 0;
        self.original = t.original;
        self.temporary = alt;
        self.touched.push(t);
        true
    }
    fn tick(&mut self, owner: H) -> bool {
        let Some(mut t) = Target::find(owner) else {
            self.missed += 1;
            return self.missed < 6;
        };
        self.missed = 0;
        if let Some(prev) = self.touched.iter_mut().find(|p| p.thread == t.thread) {
            prev.primary = t.primary;
            prev.focus = t.focus;
            if t.original == self.temporary {
                prev.retries = 0;
            } else {
                prev.retries = prev.retries.saturating_add(1);
                if prev.retries == 2 {
                    prev.change(self.temporary);
                }
            }
        } else {
            let was = t.original;
            if !self.local {
                t.original = self.original;
            }
            if was == self.temporary || t.change(self.temporary) {
                self.touched.push(t);
            }
        }
        true
    }
    fn end(&mut self, owner: H) {
        if self.touched.is_empty() {
            return;
        }
        let mut current = Target::find(owner);
        if let Some(ref mut active) = current {
            if let Some(old) = self.touched.iter().find(|t| t.thread == active.thread) {
                active.original = old.original;
            } else if !self.local && active.original == self.temporary {
                active.original = self.original;
            } else {
                current = None;
            }
        }
        for t in self.touched.drain(..) {
            if current.map(|v| v.thread) != Some(t.thread) {
                t.change(t.original);
            }
        }
        if let Some(active) = current {
            self.last = Some((active.thread, self.temporary, active.original, unsafe {
                GetTickCount64()
            }));
            // Even a fast tap needs a matching restoration in the message queue.
            active.change(active.original);
        }
        self.temporary = 0;
    }
}

// Only the shortcut's modifiers are tracked. Neither text keys nor typed
// characters are stored. A consumed modifier stays neutral until physical up.
#[derive(Default)]
struct Chord {
    mode: u8,
    down: u8,
    neutral: u8,
    held: bool,
    ctrl_side: u32,
    caps_pending: bool,
}
#[derive(Debug, PartialEq)]
enum Action {
    Pass,
    Consume,
    TapCaps,
    Begin(u32),
    End,
}
impl Chord {
    fn update(&mut self, key: u32, up: bool) -> Action {
        // For Ctrl+Caps, remember which physical Ctrl we saw. Ctrl+Alt
        // continues to use the left pair only, avoiding AltGr collisions.
        if self.mode == 1 && matches!(key, CTRL | RCTRL) {
            if self.down & 1 != 0 && self.ctrl_side != key {
                return Action::Pass;
            }
            if self.down & 1 == 0 && !up {
                self.ctrl_side = key;
            }
        }
        let single = self.mode == 2;
        let first = if single {
            RIGHT_ALT
        } else if self.mode == 1 && self.ctrl_side == RCTRL {
            RCTRL
        } else {
            CTRL
        };
        let second = if self.mode == 1 { CAPS } else { ALT };
        let bit = if key == first {
            1
        } else if !single && key == second {
            2
        } else {
            return Action::Pass;
        };
        let muted = self.neutral & bit != 0;
        let normal = if muted { Action::Consume } else { Action::Pass };
        if up {
            if self.down & bit == 0 {
                return Action::Pass;
            }
            self.down &= !bit;
            self.neutral &= !bit;
            if key == CAPS && self.caps_pending {
                self.caps_pending = false;
                return Action::TapCaps;
            }
            if self.held {
                self.held = false;
                return Action::End;
            }
            return normal;
        }
        if self.down & bit != 0 {
            return normal;
        }
        self.down |= bit;
        // Never toggle the Caps LED on a chord, even if Caps reached
        // Windows a few milliseconds before Ctrl. Replay only a solo tap.
        if key == CAPS && self.down == 2 {
            self.neutral |= 2;
            self.caps_pending = true;
            return Action::Consume;
        }
        if !single && self.down != 3 {
            return Action::Pass;
        }
        self.caps_pending = false;
        Action::Begin(if single || self.neutral & (3 ^ bit) != 0 {
            0
        } else if bit == 1 {
            second
        } else {
            first
        })
    }
    fn accept(&mut self) {
        self.held = true;
        self.neutral = self.down;
    }
}

fn release_first(key: u32) -> bool {
    // The first modifier was already delivered. Send its key-up, so typing
    // doesn't run shortcuts. Mask a solitary Alt tap to avoid opening menus.
    const CTL: [Input; 1] = [Input::physical(0x1d, false, true, OWN_INPUT)];
    const RCTL: [Input; 1] = [Input::physical(0x1d, true, true, OWN_INPUT)];
    const TAP: [Input; 2] = [
        Input::physical(0x3a, false, false, OWN_INPUT),
        Input::physical(0x3a, false, true, OWN_INPUT),
    ];
    const MENU: [Input; 3] = [
        Input::key(0xE8, 0, false),
        Input::key(0xE8, 0, true),
        Input::key(ALT as u16, 0x38, true),
    ];
    let list: &[Input] = match key {
        CTRL => &CTL,
        RCTRL => &RCTL,
        CAPS => &TAP,
        ALT => &MENU,
        0 => return true,
        _ => return false,
    };
    unsafe {
        SendInput(list.len() as u32, list.as_ptr(), size_of::<Input>() as i32) == list.len() as u32
    }
}

#[derive(Default)]
struct Engine {
    window: H,
    hook: H,
    pair: Pair,
    chord: Chord,
    session: Session,
}
impl Engine {
    fn finish(&mut self, target: H) {
        self.session.end(target);
        unsafe {
            KillTimer(self.window, WATCH);
            PostMessageW(self.window, STATUS, 0, 0);
        }
    }
    fn reset(&mut self) {
        if self.hook != 0 {
            unsafe {
                UnhookWindowsHookEx(self.hook);
            }
            self.hook = 0;
        }
        if self.chord.held {
            self.finish(unsafe { GetForegroundWindow() });
        }
        self.chord = Chord::default();
    }
    fn event(
        &mut self,
        key: u32,
        up: bool,
        target: impl Fn() -> H,
        release: impl Fn(u32) -> bool,
    ) -> bool {
        match self.chord.update(key, up) {
            Action::Pass => false,
            Action::Consume => true,
            Action::TapCaps => {
                release(CAPS);
                true
            }
            Action::End => {
                self.finish(target());
                true
            }
            Action::Begin(first) => {
                let w = target();
                if !self.session.begin(w, self.pair) {
                    return false;
                }
                if !release(first) {
                    self.session.end(w);
                    return false;
                }
                self.chord.accept();
                unsafe {
                    SetTimer(self.window, WATCH, 45, 0);
                    PostMessageW(self.window, STATUS, 1, 0);
                }
                true
            }
        }
    }
}
thread_local! {static ENGINE:RefCell<Engine>=RefCell::new(Engine::default());}
fn shortcut_key(vk: u32, scan: u32, flags: u32, extra: usize, mode: u8) -> Option<u32> {
    if extra == OWN_INPUT || flags & 2 != 0 {
        return None;
    }
    let key = match vk {
        VK_CONTROL if flags & 1 != 0 => RCTRL,
        VK_CONTROL => CTRL,
        other => other,
    };
    if flags & 0x10 != 0 {
        // Keyboard remappers may emit an ordinary injected Ctrl or Caps.
        // Exclude synthetic AltGr Ctrl and our own modifier releases.
        if mode != 1 || !matches!(key, CTRL | RCTRL | CAPS) || scan == 0x21d {
            return None;
        }
    }
    Some(key)
}
unsafe extern "system" fn filter(code: i32, w: usize, l: isize) -> isize {
    if code == 0 && l != 0 {
        let input = l as *const u32;
        let key = *input;
        if matches!(key, VK_CONTROL | CTRL | RCTRL | ALT | RIGHT_ALT | CAPS) {
            let flags = *input.add(2);
            let scan = *input.add(1);
            let extra = *(input.add(4) as *const usize);
            if ENGINE.with(|engine| {
                engine.try_borrow_mut().is_ok_and(|mut e| {
                    let Some(key) = shortcut_key(key, scan, flags, extra, e.chord.mode) else {
                        return false;
                    };
                    // A Ctrl already held when the filter was enabled might
                    // not have sent a down event to this instance.
                    if key == CAPS && flags & 0x80 == 0 && e.chord.mode == 1 && e.chord.down == 0 {
                        for ctrl in [CTRL, RCTRL] {
                            if GetAsyncKeyState(ctrl as i32) < 0 {
                                e.chord.update(ctrl, false);
                                break;
                            }
                        }
                    }
                    e.event(
                        key,
                        flags & 0x80 != 0,
                        || GetForegroundWindow(),
                        release_first,
                    )
                })
            }) {
                return 1;
            }
        }
    }
    CallNextHookEx(0, code, w, l)
}
pub fn configure(window: H, pair: Pair, mode: u8, on: bool) -> bool {
    ENGINE.with(|state| {
        let mut s = state.borrow_mut();
        s.reset();
        s.window = window;
        s.pair = pair;
        s.chord.mode = mode;
        if on && pair.valid() {
            s.hook = unsafe { SetWindowsHookExW(13, filter, module(), 0) };
        }
        s.hook != 0
    })
}
pub fn is_held() -> bool {
    ENGINE.with(|v| v.try_borrow().is_ok_and(|e| e.chord.held))
}
#[cfg(not(probe))]
pub fn tick() {
    ENGINE.with(|cell| {
        let Ok(mut e) = cell.try_borrow_mut() else {
            return;
        };
        if e.chord.held && !e.session.tick(unsafe { GetForegroundWindow() }) {
            e.chord = Chord {
                mode: e.chord.mode,
                ..Default::default()
            };
            e.finish(0);
        }
    });
}
pub fn stop() {
    ENGINE.with(|s| s.borrow_mut().reset());
}
#[cfg(probe)]
pub fn simulate(w: H, key: u32, up: bool) -> bool {
    ENGINE.with(|e| e.borrow_mut().event(key, up, || w, |_| true))
}
#[cfg(probe)]
pub fn watch_test(w: H) {
    ENGINE.with(|s| {
        let mut e = s.borrow_mut();
        if e.chord.held {
            e.session.tick(w);
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_orders() {
        for a in [ALT, CTRL] {
            for up in [ALT, CTRL] {
                let b = CTRL ^ ALT ^ a;
                let mut c = Chord::default();
                assert_eq!(c.update(a, false), Action::Pass);
                assert_eq!(c.update(b, false), Action::Begin(a));
                c.accept();
                for _ in 0..50 {
                    assert_eq!(c.update(a, false), Action::Consume);
                    assert_eq!(c.update(b, false), Action::Consume);
                }
                for ch in 0x20..=0x5a {
                    assert_eq!(c.update(ch, false), Action::Pass);
                }
                assert_eq!(c.update(up, true), Action::End);
                assert_eq!(c.update(up, false), Action::Begin(0));
                c.accept();
                assert_eq!(c.update(a, true), Action::End);
                assert_eq!(c.update(b, true), Action::Consume);
                assert_eq!(c.down, 0);
            }
        }
    }
    #[test]
    fn caps_sequence() {
        let mut c = Chord {
            mode: 1,
            ..Default::default()
        };
        assert_eq!(c.update(CAPS, false), Action::Consume);
        assert_eq!(c.update(CAPS, false), Action::Consume);
        assert_eq!(c.update(CAPS, true), Action::TapCaps);
        assert_eq!(c.update(CAPS, true), Action::Pass);
        assert_eq!(c.update(CTRL, false), Action::Pass);
        assert_eq!(c.update(CAPS, false), Action::Begin(CTRL));
        c.accept();
        assert_eq!(c.update(CAPS, true), Action::End);
        assert_eq!(c.update(CTRL, true), Action::Consume);
    }
    #[test]
    fn caps_all_orders() {
        for ctrl in [CTRL, RCTRL] {
            for first in [ctrl, CAPS] {
                for up in [ctrl, CAPS] {
                    let mut c = Chord {
                        mode: 1,
                        ..Default::default()
                    };
                    let first_action = if first == CAPS {
                        Action::Consume
                    } else {
                        Action::Pass
                    };
                    let other = ctrl ^ CAPS ^ first;
                    assert_eq!(c.update(first, false), first_action);
                    assert_eq!(
                        c.update(other, false),
                        Action::Begin(if first == CAPS { 0 } else { ctrl })
                    );
                    c.accept();
                    for _ in 0..20 {
                        assert_eq!(c.update(CAPS, false), Action::Consume);
                        assert_eq!(c.update(ctrl, false), Action::Consume);
                        assert_eq!(c.update(0x41, false), Action::Pass);
                    }
                    assert_eq!(c.update(up, true), Action::End);
                    assert_eq!(c.update(up, false), Action::Begin(0));
                    c.accept();
                    assert_eq!(c.update(CAPS, true), Action::End);
                    assert_eq!(c.update(ctrl, true), Action::Consume);
                    assert!(!c.held && !c.caps_pending && c.down == 0 && c.neutral == 0);
                }
            }
        }
    }
    #[test]
    fn keyboard_events() {
        assert_eq!(shortcut_key(VK_CONTROL, 29, 0, 0, 1), Some(CTRL));
        assert_eq!(shortcut_key(VK_CONTROL, 29, 1, 0, 1), Some(RCTRL));
        assert_eq!(shortcut_key(CAPS, 58, 16, 0, 1), Some(CAPS));
        assert_eq!(shortcut_key(CAPS, 58, 16, OWN_INPUT, 1), None);
        assert_eq!(shortcut_key(CTRL, 29, 144, OWN_INPUT, 1), None);
        assert_eq!(shortcut_key(CTRL, 0x21d, 16, 0, 1), None);
        assert_eq!(shortcut_key(CTRL, 29, 16, 0, 0), None);
        let mut c = Chord::default();
        assert_eq!(c.update(RCTRL, false), Action::Pass);
        assert_eq!(c.update(ALT, false), Action::Pass);
    }
    #[test]
    fn right_alt() {
        let mut c = Chord {
            mode: 2,
            ..Default::default()
        };
        assert_eq!(c.update(ALT, false), Action::Pass);
        assert_eq!(c.update(RIGHT_ALT, false), Action::Begin(0));
        c.accept();
        assert_eq!(c.update(RIGHT_ALT, true), Action::End);
    }
    #[test]
    fn choose_layout() {
        let mut p = Pair::default();
        p.check(&[0x4010c01, 0x4090409, 0x40c040c]);
        assert_eq!(p.other(0x4090409), 0x4010c01);
        assert_eq!(p.other(0x4010c01), 0x4090409);
        assert_eq!(p.other(0x40c040c), p.0);
        p.select(1, p.0);
        assert_eq!(p.0, 0x4010c01);
        p.check(&[0x4090409]);
        assert!(!p.valid());
    }
    #[test]
    fn unsupported_target() {
        let mut e = Engine::default();
        assert!(!e.event(CTRL, false, || 0, |_| false));
        assert!(!e.event(ALT, false, || 0, |_| false));
        assert!(!e.chord.held);
    }
}
