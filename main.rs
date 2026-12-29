#![windows_subsystem = "windows"]
#![allow(non_snake_case, non_camel_case_types, clippy::upper_case_acronyms)]
mod sim;
use sim::*;
use std::{ffi::c_void, mem::{size_of, zeroed}, ptr::{null, null_mut}, time::Instant};

type H = *mut c_void;
#[repr(C)] #[derive(Clone, Copy, PartialEq, Default)] struct RECT { l: i32, t: i32, r: i32, b: i32 }
#[repr(C)] #[derive(Clone, Copy, PartialEq, Default)] struct POINT { x: i32, y: i32 }
#[repr(C)] struct MSG { h: H, m: u32, w: usize, l: isize, t: u32, p: POINT, x: u32 }
#[repr(C)] struct WNDCLASS { style: u32, proc_: unsafe extern "system" fn(H, u32, usize, isize) -> isize, a: i32, b: i32, inst: H, icon: H, cur: H, bg: H, menu: *const u16, name: *const u16 }
#[repr(C)] struct PAINT { dc: H, erase: i32, r: RECT, a: i32, b: i32, c: [u8; 32] }
#[repr(C)] struct MONINFO { size: u32, mon: RECT, work: RECT, flags: u32 }
#[repr(C)] struct BMI { size: u32, w: i32, h: i32, planes: u16, bits: u16, comp: u32, img: u32, x: i32, y: i32, used: u32, imp: u32, pal: [u32; 256] }
#[repr(C)] struct NID { size: u32, h: H, id: u32, flags: u32, msg: u32, icon: H, tip: [u16; 128], state: u32, mask: u32, info: [u16; 256], ver: u32, title: [u16; 64], iflags: u32, guid: [u8; 16], balloon: H }

#[link(name = "user32")] extern "system" {
    fn RegisterClassW(c: *const WNDCLASS) -> u16;
    fn CreateWindowExW(ex: u32, c: *const u16, n: *const u16, st: u32, x: i32, y: i32, w: i32, h: i32, p: H, m: H, i: H, l: H) -> H;
    fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    fn DestroyWindow(h: H) -> i32;
    fn IsWindow(h: H) -> i32;
    fn SetLayeredWindowAttributes(h: H, k: u32, a: u8, f: u32) -> i32;
    fn SetWindowPos(h: H, a: H, x: i32, y: i32, w: i32, he: i32, f: u32) -> i32;
    fn GetWindowRect(h: H, r: *mut RECT) -> i32;
    fn GetWindowLongW(h: H, i: i32) -> i32;
    fn FindWindowW(c: *const u16, n: *const u16) -> H;
    fn FindWindowExW(p: H, a: H, c: *const u16, n: *const u16) -> H;
    fn SendMessageTimeoutW(h: H, m: u32, w: usize, l: isize, f: u32, t: u32, r: *mut usize) -> isize;
    fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    fn PeekMessageW(m: *mut MSG, h: H, a: u32, b: u32, r: u32) -> i32;
    fn DispatchMessageW(m: *const MSG) -> isize;
    fn MsgWaitForMultipleObjects(n: u32, h: *const H, all: i32, ms: u32, mask: u32) -> u32;
    fn PostQuitMessage(c: i32);
    fn RegisterWindowMessageW(s: *const u16) -> u32;
    fn GetCursorPos(p: *mut POINT) -> i32;
    fn WindowFromPoint(p: POINT) -> H;
    fn GetAncestor(h: H, f: u32) -> H;
    fn EnumDisplayMonitors(dc: H, r: *const RECT, f: unsafe extern "system" fn(H, H, *mut RECT, isize) -> i32, l: isize) -> i32;
    fn GetMonitorInfoW(m: H, i: *mut MONINFO) -> i32;
    fn BeginPaint(h: H, p: *mut PAINT) -> H;
    fn EndPaint(h: H, p: *const PAINT) -> i32;
    fn GetDC(h: H) -> H;
    fn ReleaseDC(h: H, dc: H) -> i32;
    fn CreatePopupMenu() -> H;
    fn DestroyMenu(m: H) -> i32;
    fn AppendMenuW(m: H, f: u32, id: usize, s: *const u16) -> i32;
    fn TrackPopupMenu(m: H, f: u32, x: i32, y: i32, r: i32, h: H, rc: *const RECT) -> i32;
    fn SetForegroundWindow(h: H) -> i32;
    fn LoadImageW(module: H, name: *const u16, kind: u32, width: i32, height: i32, flags: u32) -> H;
    fn GetSystemMetrics(index: i32) -> i32;
}
#[link(name = "gdi32")] extern "system" {
    fn CreateCompatibleDC(dc: H) -> H;
    fn CreateDIBSection(dc: H, b: *const BMI, u: u32, p: *mut *mut u8, s: H, o: u32) -> H;
    fn SelectObject(dc: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn DeleteDC(dc: H) -> i32;
    fn ExtCreateRegion(x: H, n: u32, d: *const RECT) -> H;
    fn SelectClipRgn(dc: H, r: H) -> i32;
    fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, sx: i32, sy: i32, op: u32) -> i32;
}
#[link(name = "shcore")] extern "system" { fn GetDpiForMonitor(m: H, t: i32, x: *mut u32, y: *mut u32) -> i32; }
#[link(name = "shell32")] extern "system" { fn Shell_NotifyIconW(m: u32, d: *const NID) -> i32; }
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> H; }
#[link(name = "advapi32")] extern "system" {
    fn RegGetValueW(k: H, s: *const u16, v: *const u16, f: u32, t: *mut u32, d: *mut c_void, n: *mut u32) -> i32;
    fn RegSetKeyValueW(k: H, s: *const u16, v: *const u16, t: u32, d: *const c_void, n: u32) -> i32;
    fn RegDeleteKeyValueW(k: H, s: *const u16, v: *const u16) -> i32;
}

/// Idle frame interval in seconds.
const TICK: f32 = 0.081;

fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

/// Per-monitor desktop window, indexed bitmap and simulation.
struct Screen {
    h: H, mon: RECT, cell: i32, ox: i32, oy: i32, wd: i32, ht: i32,
    dc: H, bmp: H, bits: *mut u8, sprites: Vec<u8>, region: Vec<RECT>, field: Field, visible: bool,
}
impl Screen {
    /// Update one sprite in the backing bitmap and return its clipped rectangle.
    unsafe fn put(&mut self, i: usize) -> RECT {
        let s = self.cell;
        let (x, y) = (self.ox + (i % self.field.cols) as i32 * s, self.oy + (i / self.field.cols) as i32 * s);
        let r = RECT { l: x.max(0), t: y.max(0), r: (x + s).min(self.wd), b: (y + s).min(self.ht) };
        let stride = (self.wd + 3) & !3;
        for py in r.t..r.b {
            let from = ((py - y) * s * 3 + self.field.cur[i] as i32 * s + r.l - x) as usize;
            let n = (r.r - r.l).max(0) as usize;
            std::ptr::copy_nonoverlapping(self.sprites[from..from + n].as_ptr(), self.bits.add((py * stride + r.l) as usize), n);
        }
        r
    }
    /// Choose a partial or full copy based on the number of dirty cells.
    unsafe fn present(&mut self) {
        if self.field.changed.is_empty() { return; }
        // Creating thousands of clip rectangles costs more than a full blit.
        // Only the changed sprites need to be updated in memory.
        if self.field.changed.len() > 96 {
            for k in 0..self.field.changed.len() {
                self.put(self.field.changed[k] as usize);
            }
            let dc = GetDC(self.h);
            BitBlt(dc, 0, 0, self.wd, self.ht, self.dc, 0, 0, 0xCC0020);
            ReleaseDC(self.h, dc);
            return;
        }
        let mut changed = std::mem::take(&mut self.field.changed);
        changed.sort_unstable(); // Windows expects rectangles in scanline order.
        self.region.clear();
        self.region.push(RECT::default()); // Reserve 32 bytes for the RGNDATA header.
        self.region.push(RECT::default());
        let mut b = RECT { l: self.wd, t: self.ht, r: 0, b: 0 };
        for &i in &changed {
            let r = self.put(i as usize);
            if r.l >= r.r || r.t >= r.b { continue; }
            b = RECT { l: b.l.min(r.l), t: b.t.min(r.t), r: b.r.max(r.r), b: b.b.max(r.b) };
            let k = self.region.len() - 1;
            let last = &mut self.region[k];
            if k > 1 && last.t == r.t && last.r == r.l { last.r = r.r } else { self.region.push(r) }
        }
        self.field.changed = changed;
        let n = self.region.len() as i32 - 2;
        if n == 0 { return; }
        self.region[0] = RECT { l: 32, t: 1, r: n, b: n * 16 };
        self.region[1] = b;
        let rgn = ExtCreateRegion(null_mut(), 32 + n as u32 * 16, self.region.as_ptr());
        let dc = GetDC(self.h);
        SelectClipRgn(dc, rgn);
        BitBlt(dc, b.l, b.t, b.r - b.l, b.b - b.t, self.dc, b.l, b.t, 0xCC0020);
        ReleaseDC(self.h, dc);
        DeleteObject(rgn);
    }
}
impl Drop for Screen {
    fn drop(&mut self) { unsafe { DestroyWindow(self.h); DeleteDC(self.dc); DeleteObject(self.bmp); } }
}

struct App { language: Language, ctl: H, screens: Vec<Screen>, rng: Rng, weather: Weather, paused: bool, always: bool, rebuild: bool, taskbar: u32, icon: H }
static mut APP: *mut App = null_mut();

const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const HKCU: H = 0x80000001u32 as i32 as isize as H;
const NAME: &str = "ClaudeSnow";

unsafe fn autostart() -> bool { RegGetValueW(HKCU, w(RUN).as_ptr(), w(NAME).as_ptr(), 2, null_mut(), null_mut(), null_mut()) == 0 }
unsafe fn toggle_autostart() {
    if autostart() { RegDeleteKeyValueW(HKCU, w(RUN).as_ptr(), w(NAME).as_ptr()); }
    else if let Ok(p) = std::env::current_exe() {
        let v = w(&format!("\"{}\"", p.display()));
        RegSetKeyValueW(HKCU, w(RUN).as_ptr(), w(NAME).as_ptr(), 1, v.as_ptr() as _, v.len() as u32 * 2);
    }
}

unsafe fn tray(app: &App, op: u32) {
    let mut d: NID = zeroed();
    d.size = size_of::<NID>() as u32; d.h = app.ctl; d.id = 1; d.flags = 7; d.msg = 0x8001; d.icon = app.icon;
    for (a, b) in d.tip.iter_mut().zip(w("Claude Snow")) { *a = b; }
    Shell_NotifyIconW(op, &d);
}

unsafe fn make_icon() -> H {
    // Load the nearest size from the same icon group used by Explorer.
    let size = GetSystemMetrics(49); // SM_CXSMICON
    LoadImageW(GetModuleHandleW(null()), 1 as *const u16, 1, size, size, 0x8000)
}

unsafe extern "system" fn on_monitor(m: H, _: H, _: *mut RECT, l: isize) -> i32 {
    let mut i: MONINFO = zeroed(); i.size = size_of::<MONINFO>() as u32;
    let (mut dx, mut dy) = (96, 96);
    if GetMonitorInfoW(m, &mut i) != 0 {
        GetDpiForMonitor(m, 0, &mut dx, &mut dy);
        (*(l as *mut Vec<(RECT, RECT, u32)>)).push((i.mon, i.work, dx));
    }
    1
}

/// Return the desktop parent and the icon layer to keep above the animation.
unsafe fn desktop() -> Option<(H, H)> {
    let prog = FindWindowW(w("Progman").as_ptr(), null());
    if prog.is_null() { return None; }
    let mut r = 0;
    SendMessageTimeoutW(prog, 0x052C, 0xD, 1, 0, 1000, &mut r);
    let (dv, ww) = (w("SHELLDLL_DefView"), w("WorkerW"));
    let view = FindWindowExW(prog, null_mut(), dv.as_ptr(), null());
    if GetWindowLongW(prog, -20) & 0x200000 != 0 && !view.is_null() { return Some((prog, view)); } // Windows 11 24H2+
    let mut h = null_mut(); // Older versions of Windows
    loop {
        h = FindWindowExW(null_mut(), h, ww.as_ptr(), null());
        if h.is_null() { return None; }
        if !FindWindowExW(h, null_mut(), dv.as_ptr(), null()).is_null() {
            let back = FindWindowExW(null_mut(), h, ww.as_ptr(), null());
            return if back.is_null() { None } else { Some((back, null_mut())) };
        }
    }
}

unsafe fn build(app: &mut App) -> bool {
    let Some((parent, above)) = desktop() else { return false };
    let mut mons: Vec<(RECT, RECT, u32)> = Vec::new();
    EnumDisplayMonitors(null_mut(), null(), on_monitor, &mut mons as *mut _ as isize);
    let mut org = RECT::default();
    GetWindowRect(parent, &mut org);
    let mut old = std::mem::take(&mut app.screens);
    for (mon, work, dpi) in mons {
        let (mw, mh) = (mon.r - mon.l, mon.b - mon.t);
        let cell = ((dpi as f32 / 96.0 * 9.6).round() as i32).max(6);
        // Align the snow with the taskbar.
        let floor = work.b - mon.t;
        let cols = (mw + cell - 1) / cell;
        let rows = (floor + cell - 1) / cell;
        let (ox, oy) = ((mw - cols * cell) / 2, floor - rows * cell);
        let h = CreateWindowExW(0x08080080, w("ClaudeSnowScreen").as_ptr(), null(), 0x40000000, mon.l - org.l, mon.t - org.t, mw, mh, parent, null_mut(), GetModuleHandleW(null()), null_mut());
        if h.is_null() { return false; }
        SetLayeredWindowAttributes(h, 0, 255, 2);

        let dc = CreateCompatibleDC(null_mut());
        let b = BMI { size: 40, w: mw, h: -mh, planes: 1, bits: 8, comp: 0, img: 0, x: 0, y: 0, used: 256, imp: 0, pal: palette() };
        let mut bits = null_mut();
        let bmp = CreateDIBSection(null_mut(), &b, 0, &mut bits, null_mut(), 0);
        if bmp.is_null() { DeleteDC(dc); DestroyWindow(h); return false; }
        SelectObject(dc, bmp);

        // Preserve snowdrifts when the monitor geometry is unchanged.
        let same = old.iter().position(|s| s.mon == mon && s.field.cols == cols as usize && s.field.rows == rows as usize);
        let mut field = Field::new(cols as usize, rows as usize, &mut app.rng);
        if let Some(k) = same { std::mem::swap(&mut field, &mut old[k].field); }
        let mut s = Screen { h, mon, cell, ox, oy, wd: mw, ht: mh, dc, bmp, bits, sprites: sprites(cell as usize), region: Vec::new(), field, visible: true };
        for i in 0..s.field.cur.len() { s.put(i); }
        app.screens.push(s);
        SetWindowPos(h, above, 0, 0, 0, 0, 0x53); // Show the window directly below the desktop icons.
    }
    !app.screens.is_empty()
}

/// Does the window belong to the desktop shell?
unsafe fn is_desktop(h: H, prog: H) -> bool {
    if h.is_null() { return false; }
    let root = GetAncestor(h, 2);
    root == prog || !FindWindowExW(root, null_mut(), w("SHELLDLL_DefView").as_ptr(), null()).is_null()
}

/// Sample a 9 by 5 grid to check desktop visibility on this monitor.
unsafe fn desktop_visible(r: &RECT, prog: H) -> bool {
    let (mw, mh) = (r.r - r.l, r.b - r.t);
    let mut seen = null_mut(); // Skip consecutive hits on the same window.
    (0..45).any(|k| {
        let h = WindowFromPoint(POINT { x: r.l + mw * (2 * (k % 9) + 1) / 18, y: r.t + mh * (2 * (k / 9) + 1) / 10 });
        if h == seen { return false; }
        seen = h;
        is_desktop(h, prog)
    })
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Language { English, French }

const SETTINGS: &str = r"Software\ClaudeSnow";
const LANGUAGE: &str = "Language";

impl Language {
    unsafe fn load() -> Self {
        let mut value = 0u32;
        let mut bytes = size_of::<u32>() as u32;
        let result = RegGetValueW(HKCU, w(SETTINGS).as_ptr(), w(LANGUAGE).as_ptr(),
                                  0x10, null_mut(), (&mut value as *mut u32).cast(), &mut bytes);
        if result == 0 && value == 1 { Self::French } else { Self::English }
    }

    unsafe fn save(self) {
        let value = (self == Self::French) as u32;
        RegSetKeyValueW(HKCU, w(SETTINGS).as_ptr(), w(LANGUAGE).as_ptr(), 4,
                        (&value as *const u32).cast(), size_of::<u32>() as u32);
    }

    fn labels(self) -> [&'static str; 6] {
        match self {
            Self::English => ["Start a storm", "Clear the ground", "Pause",
                              "Start with Windows", "Language", "Quit"],
            Self::French => ["Déclencher une tempête", "Effacer la neige au sol", "Pause",
                             "Lancer au démarrage de Windows", "Langue", "Quitter"],
        }
    }
}

unsafe fn menu(app: &mut App) {
    let m = CreatePopupMenu();
    let item = |id: usize, s: &str, on: bool| { AppendMenuW(m, if on { 8 } else { 0 }, id, w(s).as_ptr()); };
    let [storm, clear, pause, startup, language, quit] = app.language.labels();
    item(1, storm, false);
    item(2, clear, false);
    item(3, pause, app.paused);
    AppendMenuW(m, 0x800, 0, null());
    item(4, startup, autostart());
    let languages = CreatePopupMenu();
    for (id, label, lang) in [(6, "English", Language::English), (7, "Français", Language::French)] {
        AppendMenuW(languages, if app.language == lang { 8 } else { 0 }, id, w(label).as_ptr());
    }
    AppendMenuW(m, 0x10, languages as usize, w(language).as_ptr());
    item(5, quit, false);
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(app.ctl);
    let c = TrackPopupMenu(m, 0x182, p.x, p.y, 0, app.ctl, null());
    DestroyMenu(m);
    match c {
        1 => app.weather.start_storm(),
        2 => for s in &mut app.screens { s.field.clear() },
        3 => app.paused = !app.paused,
        4 => toggle_autostart(),
        5 => PostQuitMessage(0),
        6 | 7 => {
            app.language = if c == 6 { Language::English } else { Language::French };
            app.language.save();
        }
        _ => {}
    }
}

unsafe extern "system" fn ctl_proc(h: H, m: u32, wp: usize, l: isize) -> isize {
    if !APP.is_null() {
        let app = &mut *APP;
        match m {
            0x8001 if l == 0x205 || l == 0x202 => { menu(app); return 0; }
            0x8002 => { app.weather.start_storm(); return 0; }
            0x7E => app.rebuild = true,               // Display change
            0x1A if wp == 0x2F => app.rebuild = true, // Work area change
            0x10 => { PostQuitMessage(0); return 0; }
            _ if m == app.taskbar => { app.rebuild = true; tray(app, 0); }
            _ => {}
        }
    }
    DefWindowProcW(h, m, wp, l)
}

unsafe extern "system" fn screen_proc(h: H, m: u32, wp: usize, l: isize) -> isize {
    match m {
        0x0F => {
            let mut p: PAINT = zeroed();
            let dc = BeginPaint(h, &mut p);
            if !APP.is_null() {
                if let Some(s) = (*APP).screens.iter().find(|s| s.h == h) {
                    BitBlt(dc, p.r.l, p.r.t, p.r.r - p.r.l, p.r.b - p.r.t, s.dc, p.r.l, p.r.t, 0xCC0020);
                }
            }
            EndPaint(h, &p);
            0
        }
        0x14 => 1,
        0x84 => -1, // Pass mouse events through to the desktop.
        _ => DefWindowProcW(h, m, wp, l),
    }
}

/// Headless render: --shot output.bmp width height cell seconds storm(0/1) sweep(0/1)
fn shot(a: &[String]) {
    let n = |i: usize| a[i].parse::<usize>().unwrap();
    let (wd, ht, cell) = (n(1), n(2), n(3));
    let mut r = Rng::new(12345);
    let mut wt = Weather::new(&mut r);
    let (cols, rows) = (wd / cell, ht / cell);
    let mut f = Field::new(cols, rows, &mut r);
    let steps = (n(4) as f32 / TICK) as usize;
    for k in 0..steps {
        if n(5) == 1 && k + 200 == steps { wt.start_storm(); }
        wt.step(TICK, &mut r);
        if n(6) == 1 && k + 12 > steps {
            let x = (k + 12 - steps) as f32 * 4.0 + 20.0;
            f.sweep((x, rows as f32 - 9.0), (x + 4.0, rows as f32 - 9.0), TICK, &mut r);
        }
        f.step(TICK, &wt, &mut r);
    }
    let (sp, pal) = (sprites(cell), palette());
    let mut out = vec![0u8; 54];
    out[0] = b'B'; out[1] = b'M'; out[10] = 54; out[14] = 40; out[26] = 1; out[28] = 32;
    out[2..6].copy_from_slice(&((54 + wd * ht * 4) as u32).to_le_bytes());
    out[18..22].copy_from_slice(&(wd as i32).to_le_bytes());
    out[22..26].copy_from_slice(&(-(ht as i32)).to_le_bytes());
    for y in 0..ht { for x in 0..wd {
        let (c, q) = (x / cell, y / cell);
        let v = if c < cols && q < rows { pal[sp[(y % cell) * cell * 3 + f.cur[q * cols + c] as usize * cell + x % cell] as usize] } else { BG };
        out.extend_from_slice(&v.to_le_bytes());
    }}
    std::fs::write(&a[0], out).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 8 && args[0] == "--shot" { return shot(&args[1..]); }
    unsafe {
        let cls = w("ClaudeSnowControl");
        let running = FindWindowW(cls.as_ptr(), null());
        if args.iter().any(|a| a == "--quit") { if !running.is_null() { PostMessageW(running, 0x10, 0, 0); } return; }
        if args.iter().any(|a| a == "--storm") && !running.is_null() { PostMessageW(running, 0x8002, 0, 0); return; }
        if !running.is_null() { return; }

        let inst = GetModuleHandleW(null());
        for (n, p) in [(&cls, ctl_proc as unsafe extern "system" fn(H, u32, usize, isize) -> isize), (&w("ClaudeSnowScreen"), screen_proc)] {
            RegisterClassW(&WNDCLASS { style: 0, proc_: p, a: 0, b: 0, inst, icon: null_mut(), cur: null_mut(), bg: null_mut(), menu: null(), name: n.as_ptr() });
        }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() ^ d.as_secs() as u32).unwrap_or(1);
        let mut rng = Rng::new(seed);
        let weather = Weather::new(&mut rng);
        let ctl = CreateWindowExW(0x80, cls.as_ptr(), null(), 0x80000000, 0, 0, 0, 0, null_mut(), null_mut(), inst, null_mut());
        let app: &'static mut App = Box::leak(Box::new(App {
            language: Language::load(),
            ctl, screens: Vec::new(), rng, weather, paused: false, always: args.iter().any(|a| a == "--always"), rebuild: true,
            taskbar: RegisterWindowMessageW(w("TaskbarCreated").as_ptr()), icon: make_icon(),
        }));
        APP = app;
        let app = &mut *APP;
        tray(app, 0);
        run(app);
        tray(app, 2);
        app.screens.clear();
    }
}

// Wake the animation without changing the system timer resolution.
#[link(name = "kernel32")]
extern "system" {
    fn CreateWaitableTimerExW(attrs: H, name: *const u16, flags: u32, access: u32) -> H;
    fn SetWaitableTimer(timer: H, due: *const i64, period: i32, cb: H, arg: H, resume: i32) -> i32;
    fn CloseHandle(h: H) -> i32;
}

struct FrameTimer(H);
impl Drop for FrameTimer {
    fn drop(&mut self) {
        if !self.0.is_null() { unsafe { CloseHandle(self.0); } }
    }
}

unsafe fn run(app: &mut App) {
    let timer = FrameTimer(CreateWaitableTimerExW(null_mut(), null(), 2, 0x100002));
    let mut prog = null_mut();
    let mut last = Instant::now();
    let mut next_check = 0.0f32; // Seconds until the next visibility check
    let mut mouse = POINT::default();
    GetCursorPos(&mut mouse);
    let mut wait = 0u64; // Delay before the next frame, in milliseconds
    loop {
        let remaining = std::time::Duration::from_millis(wait).saturating_sub(last.elapsed());
        let due = -((remaining.as_nanos() / 100) as i64);
        if wait < 500 && due < 0 && !timer.0.is_null()
            && SetWaitableTimer(timer.0, &due, 0, null_mut(), null_mut(), 0) != 0 {
            MsgWaitForMultipleObjects(1, &timer.0, 0, wait as u32, 0x4FF);
        } else {
            MsgWaitForMultipleObjects(0, null(), 0, remaining.as_millis() as u32, 0x4FF);
        }
        let mut m: MSG = zeroed();
        while PeekMessageW(&mut m, null_mut(), 0, 0, 1) != 0 {
            if m.m == 0x12 { return; }
            DispatchMessageW(&m);
        }
        let el = last.elapsed();
        if (el.as_millis() as u64) < wait && !app.rebuild { continue; } // A message arrived before the next frame.
        last = Instant::now();
        let dt = el.as_secs_f32().clamp(0.02, 0.2);

        next_check -= el.as_secs_f32();
        if app.rebuild || app.screens.iter().any(|s| IsWindow(s.h) == 0) {
            app.rebuild = false;
            if !build(app) { app.rebuild = true; wait = 1000; continue; }
            prog = FindWindowW(w("Progman").as_ptr(), null());
            next_check = 0.0;
        }
        if next_check <= 0.0 {
            next_check = 0.5;
            for s in &mut app.screens {
                s.visible = app.always || desktop_visible(&s.mon, prog);
            }
        }
        // Sleep when no desktop is visible.
        if app.paused || !app.screens.iter().any(|s| s.visible) { wait = 500; GetCursorPos(&mut mouse); continue; }

        app.weather.step(dt, &mut app.rng);
        let mut p = mouse;
        GetCursorPos(&mut p);
        let swept = p != mouse && is_desktop(WindowFromPoint(p), prog);
        for s in &mut app.screens {
            if !s.visible { continue; }
            if swept && mouse.x >= s.mon.l && mouse.x < s.mon.r && mouse.y >= s.mon.t && mouse.y < s.mon.b
                && p.x >= s.mon.l && p.x < s.mon.r && p.y >= s.mon.t && p.y < s.mon.b {
                let g = |q: POINT| ((q.x - s.mon.l - s.ox) as f32 / s.cell as f32, (q.y - s.mon.t - s.oy) as f32 / s.cell as f32);
                s.field.sweep(g(mouse), g(p), dt, &mut app.rng);
            }
            s.field.step(dt, &app.weather, &mut app.rng);
            s.present();
        }
        mouse = p;
        // Increase the frame rate only during a storm or a visible wake.
        wait = if app.weather.storm > 0.05 || app.screens.iter().any(|s| s.visible && s.field.has_wake()) {
            33
        } else { (TICK * 1000.0) as u64 };

    }
}
