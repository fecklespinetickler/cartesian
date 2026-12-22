//! The window: a native Windows 11 frame with a translucent backdrop, holding the system's WebView2.
//! The few Windows functions needed are declared here by hand, so no outside libraries are used.
use crate::edition::NAME;
use crate::json::J;
use crate::server::Server;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, Ordering::SeqCst};
use std::sync::{Arc, Mutex, OnceLock};

pub(crate) type P = *mut c_void;
#[repr(C)] #[derive(Clone, Copy, Default)] pub(crate) struct Rect { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }
#[repr(C)] #[derive(Clone, Copy)] pub(crate) struct Guid(pub u32, pub u16, pub u16, pub [u8; 8]);
#[repr(C)] pub(crate) struct WndClass { pub size: u32, pub style: u32, pub proc: extern "system" fn(P, u32, usize, isize) -> isize, pub ce: i32, pub we: i32, pub inst: P, pub icon: P, pub cursor: P, pub brush: P, pub menu: *const u16, pub name: *const u16, pub small: P }
#[repr(C)] pub(crate) struct Msg { hwnd: P, msg: u32, w: usize, l: isize, time: u32, x: i32, y: i32, private: u32 }
#[repr(C)] #[derive(Clone, Copy)] struct Colour { a: u8, r: u8, g: u8, b: u8 }
#[link(name = "user32")] extern "system" {
    fn RegisterClassExW(c: *const WndClass) -> u16; fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: P, menu: P, inst: P, param: P) -> P; fn DefWindowProcW(h: P, m: u32, w: usize, l: isize) -> isize; fn GetMessageW(m: *mut Msg, h: P, a: u32, b: u32) -> i32; fn TranslateMessage(m: *const Msg) -> i32; fn DispatchMessageW(m: *const Msg) -> isize; fn PostQuitMessage(c: i32); fn PostMessageW(h: P, m: u32, w: usize, l: isize) -> i32; fn DestroyWindow(h: P) -> i32;
    fn ShowWindow(h: P, c: i32) -> i32; fn SetForegroundWindow(h: P) -> i32; fn FindWindowW(c: *const u16, n: *const u16) -> P; fn IsIconic(h: P) -> i32; fn GetClientRect(h: P, r: *mut Rect) -> i32; fn SetWindowPos(h: P, after: P, x: i32, y: i32, w: i32, hh: i32, f: u32) -> i32; fn LoadIconW(i: P, n: *const u16) -> P; fn LoadCursorW(i: P, n: *const u16) -> P; fn SystemParametersInfoW(a: u32, b: u32, p: P, f: u32) -> i32; fn SetProcessDpiAwarenessContext(c: isize) -> i32; fn GetDpiForSystem() -> u32; fn GetDpiForWindow(h: P) -> u32; fn MessageBoxW(h: P, t: *const u16, c: *const u16, f: u32) -> i32; fn FillRect(dc: P, r: *const Rect, b: P) -> i32; fn UpdateWindow(h: P) -> i32; fn InvalidateRect(h: P, r: *const Rect, erase: i32) -> i32; fn SetTimer(h: P, id: usize, ms: u32, f: P) -> usize; fn KillTimer(h: P, id: usize) -> i32; fn LoadImageW(i: P, n: *const u16, kind: u32, w: i32, h: i32, f: u32) -> P; fn DrawIconEx(dc: P, x: i32, y: i32, i: P, w: i32, h: i32, step: u32, b: P, f: u32) -> i32; fn DestroyIcon(i: P) -> i32; fn GetWindowPlacement(h: P, p: *mut u32) -> i32; fn SetWindowPlacement(h: P, p: *const u32) -> i32; fn GetWindowLongPtrW(h: P, i: i32) -> isize; fn SetWindowLongPtrW(h: P, i: i32, v: isize) -> isize; fn MonitorFromWindow(h: P, f: u32) -> P; fn GetMonitorInfoW(m: P, i: *mut i32) -> i32;
}
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> P; fn LoadLibraryW(n: *const u16) -> P; fn GetProcAddress(h: P, n: *const u8) -> P; fn CreateMutexW(a: P, own: i32, n: *const u16) -> P; fn OpenMutexW(a: u32, i: i32, n: *const u16) -> P; fn CloseHandle(h: P) -> i32; fn GetLastError() -> u32; }
#[link(name = "gdi32")] extern "system" { fn GetStockObject(i: i32) -> P; fn CreateSolidBrush(c: u32) -> P; fn DeleteObject(o: P) -> i32; }
#[link(name = "ole32")] extern "system" { fn CoInitializeEx(r: P, f: u32) -> i32; }
#[link(name = "shell32")] extern "system" { fn ShellExecuteW(h: P, op: *const u16, file: *const u16, p: *const u16, d: *const u16, show: i32) -> P; }
#[link(name = "advapi32")] extern "system" { fn RegGetValueW(k: P, sub: *const u16, val: *const u16, f: u32, kind: *mut u32, data: P, n: *mut u32) -> i32; }

#[repr(C)] struct Blob { n: u32, p: *mut u8 }
#[link(name = "crypt32")] extern "system" { fn CryptProtectData(i: *const Blob, d: *const u16, e: P, r: P, p: P, f: u32, o: *mut Blob) -> i32; fn CryptUnprotectData(i: *const Blob, d: *mut *mut u16, e: P, r: P, p: P, f: u32, o: *mut Blob) -> i32; }
#[link(name = "kernel32")] extern "system" { fn LocalFree(p: P) -> P; }
/// Lock some bytes so that only this Windows user on this computer can read them, or unlock them again.
pub fn seal(b: &[u8], lock: bool) -> Option<Vec<u8>> {
    let i = Blob { n: b.len() as u32, p: b.as_ptr() as *mut u8 }; let mut o = Blob { n: 0, p: null_mut() };
    unsafe { let ok = if lock { CryptProtectData(&i, null(), null_mut(), null_mut(), null_mut(), 1, &mut o) } else { CryptUnprotectData(&i, null_mut(), null_mut(), null_mut(), null_mut(), 1, &mut o) }; if ok == 0 || o.p.is_null() { return None; } let v = std::slice::from_raw_parts(o.p, o.n as usize).to_vec(); LocalFree(o.p as P); Some(v) }
}

pub(crate) fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }
pub(crate) fn reg(sub: &str, val: &str) -> Vec<u8> { let mut b = vec![0u8; 1024]; let mut n = 1024u32; let r = unsafe { RegGetValueW(0x8000_0001u32 as i32 as isize as P, wide(sub).as_ptr(), wide(val).as_ptr(), 0xffff, null_mut(), b.as_mut_ptr() as P, &mut n) }; if r == 0 { b.truncate(n as usize); b } else { vec![] } }
pub(crate) fn flag(sub: &str, val: &str, or: bool) -> bool { let b = reg(sub, val); if b.is_empty() { or } else { b[0] != 0 } }
pub(crate) const THEME: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

static HWND: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static VIEW: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
static GLASS: AtomicU32 = AtomicU32::new(0);
static SERVER: OnceLock<Arc<Server>> = OnceLock::new();
/// True until the first screen is ready. Meanwhile the window itself shows the logo.
static SPLASH: AtomicBool = AtomicBool::new(true);
static PLAIN: AtomicU32 = AtomicU32::new(0xfaf6f3);
const PAGE_READY: u32 = 0x8002;
const LOOK_CHANGED: u32 = 0x8001;
const FULL: u32 = 0x8003;
/// The window's style and place from before it filled the screen.
static BEFORE: Mutex<Option<(isize, [u32; 11])>> = Mutex::new(None);

/// Windows' accent colour as used on light and on dark backgrounds, whether Windows draws the backdrop,
/// and whether "Transparency effects" is on in Windows settings.
pub fn surroundings() -> J {
    let p = reg("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent", "AccentPalette"); let c = |i: usize| p.get(i * 4..i * 4 + 3).map(|c| format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2]));
    obj! { "glass" => GLASS.load(SeqCst) > 0, "clear" => flag(THEME, "EnableTransparency", true), "light" => c(4).unwrap_or("#005fb8".into()), "dark" => c(1).unwrap_or("#60cdff".into()) }
}
/// Open the page of Windows settings that has "Transparency effects".
pub fn open_settings() { unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide("ms-settings:colors").as_ptr(), null(), null(), 1); } }
/// Open a folder or a web address the way Windows normally does.
pub fn open(what: &str) { unsafe { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(what).as_ptr(), null(), null(), 1); } }
/// Fill the whole screen for focus mode, or go back.
pub fn full(on: bool) { let h = HWND.load(SeqCst); if !h.is_null() { unsafe { PostMessageW(h, FULL, on as usize, 0); } } }
unsafe fn fill_screen(h: P, on: bool) {
    let mut was = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
    if on && was.is_none() {
        let mut p = [0u32; 11]; p[0] = 44; GetWindowPlacement(h, p.as_mut_ptr()); let style = GetWindowLongPtrW(h, -16); *was = Some((style, p)); let mut m = [0i32; 10]; m[0] = 40; GetMonitorInfoW(MonitorFromWindow(h, 2), m.as_mut_ptr());
        SetWindowLongPtrW(h, -16, style & !0x00CF0000); SetWindowPos(h, null_mut(), m[1], m[2], m[3] - m[1], m[4] - m[2], 0x0020);
    } else if !on { if let Some((style, p)) = was.take() { SetWindowLongPtrW(h, -16, style); SetWindowPlacement(h, p.as_ptr()); SetWindowPos(h, null_mut(), 0, 0, 0, 0, 0x0027); } }
}
/// Called by the page once its own splash screen is drawn, to take over from the window's.
pub fn ready() { let h = HWND.load(SeqCst); if !h.is_null() { unsafe { PostMessageW(h, PAGE_READY, 0, 0); } } }
/// Called after a setting changes, so the frame can match.
pub fn refresh() { let h = HWND.load(SeqCst); if !h.is_null() { unsafe { PostMessageW(h, LOOK_CHANGED, 0, 0); } } }

/// A function from a Windows library that may be missing on older systems.
pub(crate) unsafe fn from_dll(dll: &str, name: &str) -> P { let h = LoadLibraryW(wide(dll).as_ptr()); if h.is_null() { null_mut() } else { GetProcAddress(h, format!("{name}\0").as_ptr()) } }
pub(crate) unsafe fn attribute(h: P, k: u32, v: u32) -> bool { static F: OnceLock<usize> = OnceLock::new(); let f = *F.get_or_init(|| from_dll("dwmapi.dll", "DwmSetWindowAttribute") as usize); if f == 0 { return false; } let f: extern "system" fn(P, u32, *const u32, u32) -> i32 = std::mem::transmute(f); f(h, k, &v, 4) >= 0 }
/// Match the title bar and backdrop to the chosen look.
unsafe fn dress(h: P) {
    let s = SERVER.get().unwrap().settings(); let dark = match s.0.as_str() { "dark" => true, "light" => false, _ => !flag(THEME, "AppsUseLightTheme", true) }; attribute(h, 20, dark as u32);
    let kind = match s.1.as_str() { "solid" => 1, "mica" => 2, _ => 3 }; let clear = flag(THEME, "EnableTransparency", true); let ok = attribute(h, 38, if clear { kind } else { 1 }) && clear && kind > 1; let plain = match (crate::edition::FM, dark) { (false, true) => 0x231711, (false, false) => 0xfaf6f3, (true, true) => 0x131a0a, (true, false) => 0xf1f6ee }; PLAIN.store(plain, SeqCst); attribute(h, 35, if ok { 0xffff_ffff } else { plain }); // title bar matches a solid page
    let f = from_dll("dwmapi.dll", "DwmExtendFrameIntoClientArea"); if !f.is_null() { let f: extern "system" fn(P, *const Rect) -> i32 = std::mem::transmute(f); let m = if ok { -1 } else { 0 }; f(h, &Rect { l: m, t: m, r: m, b: m }); } GLASS.store(if ok { kind } else { 0 }, SeqCst);
}

// ---------------------------------------------------------------- WebView2
// Each object is a pointer to a table of functions. Positions come from Microsoft's WebView2.h.
pub(crate) unsafe fn slot(o: P, i: usize) -> P { *(*(o as *const *const P)).add(i) }
macro_rules! com { ($o:expr, $i:expr, ($($t:ty),*), $($a:expr),*) => { { let f: extern "system" fn(P, $($t),*) -> i32 = std::mem::transmute(slot($o, $i)); f($o, $($a),*) } } }
pub(crate) use com;
#[repr(C)] struct Table { query: unsafe extern "system" fn(P, *const Guid, *mut P) -> i32, add: extern "system" fn(P) -> u32, release: extern "system" fn(P) -> u32, invoke: extern "system" fn(P, i32, P) -> i32 }
/// A callback object. It lives as long as the program, so it needs no reference counting.
#[repr(C)] struct Callback { table: &'static Table }
static ENV_DONE: Callback = Callback { table: &Table { query, add: keep, release: keep, invoke: env_done } };
static CTL_DONE: Callback = Callback { table: &Table { query, add: keep, release: keep, invoke: ctl_done } };
extern "system" fn keep(_: P) -> u32 { 1 }
unsafe extern "system" fn query(me: P, id: *const Guid, out: *mut P) -> i32 { const KNOWN: [(u32, u16); 3] = [(0, 0), (0x4e8a3389, 0xc9d8), (0x6c4819f3, 0xc9b7)]; let g = *id; if KNOWN.contains(&(g.0, g.1)) { *out = me; 0 } else { *out = null_mut(); 0x8000_4002u32 as i32 } }
extern "system" fn env_done(_: P, hr: i32, env: P) -> i32 { unsafe { let h = HWND.load(SeqCst); if hr < 0 || env.is_null() || com!(env, 3, (P, P), h, &CTL_DONE as *const _ as P) < 0 { fallback(hr); } } 0 }
extern "system" fn ctl_done(_: P, hr: i32, c: P) -> i32 {
    unsafe {
        if hr < 0 || c.is_null() { fallback(hr); return 0; } com!(c, 1, (),); VIEW.store(c, SeqCst); // keep a reference
        let id = Guid(0xc979903e, 0xd4ca, 0x4228, [0x92, 0xeb, 0x47, 0xee, 0x3f, 0xa9, 0x6e, 0xab]); let mut c2: P = null_mut(); if com!(c, 0, (*const Guid, *mut P), &id, &mut c2) >= 0 && !c2.is_null() { com!(c2, 27, (Colour), Colour { a: 0, r: 0, g: 0, b: 0 }); com!(c2, 2, (),); }
        fit(HWND.load(SeqCst)); let mut web: P = null_mut(); com!(c, 25, (*mut P), &mut web); let mut set: P = null_mut(); if com!(web, 3, (*mut P), &mut set) >= 0 && !set.is_null() { com!(set, 10, (i32), 0); com!(set, 12, (i32), 0); com!(set, 2, (),); }
        let u = wide(&SERVER.get().unwrap().url()); com!(web, 5, (*const u16), u.as_ptr()); com!(c, 12, (i32), 0);
    } 0
}
unsafe fn fit(h: P) { let c = VIEW.load(SeqCst); if c.is_null() { return; } if IsIconic(h) != 0 { com!(c, 4, (i32), 0); return; } let mut r = Rect::default(); GetClientRect(h, &mut r); com!(c, 6, (Rect), r); com!(c, 4, (i32), !SPLASH.load(SeqCst) as i32); }
/// The window's background, with the logo in the middle while the page loads.
unsafe fn backdrop(h: P, dc: P) {
    let mut r = Rect::default(); GetClientRect(h, &mut r); if GLASS.load(SeqCst) > 0 { FillRect(dc, &r, GetStockObject(4)); } else { let b = CreateSolidBrush(PLAIN.load(SeqCst)); FillRect(dc, &r, b); DeleteObject(b); } // black is see-through over the backdrop
    if SPLASH.load(SeqCst) { let s = GetDpiForWindow(h).max(96) as i32; let i = LoadImageW(GetModuleHandleW(null()), 1 as *const u16, 1, s, s, 0); if !i.is_null() { DrawIconEx(dc, (r.r - s) / 2, (r.b - s) / 2, i, s, s, 0, null_mut(), 3); DestroyIcon(i); } }
}
unsafe fn start_view() -> Result<(), i32> {
    let s = SERVER.get().unwrap(); let dll = s.data.join("WebView2Loader.dll"); let bytes = include_bytes!("../../src/native/WebView2Loader.dll"); if std::fs::read(&dll).map_or(true, |b| b != bytes) { let _ = std::fs::write(&dll, bytes); }
    std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", "--autoplay-policy=no-user-gesture-required"); // music as the window opens, not after the first click
    std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "00000000"); let f = from_dll(&dll.to_string_lossy(), "CreateCoreWebView2EnvironmentWithOptions"); if f.is_null() { return Err(-1); } let f: extern "system" fn(*const u16, *const u16, P, P) -> i32 = std::mem::transmute(f);
    let hr = f(null(), wide(&s.data.join("WebView").to_string_lossy()).as_ptr(), null_mut(), &ENV_DONE as *const _ as P); if hr < 0 { Err(hr) } else { Ok(()) }
}
/// Without WebView2 the app still works in the default browser while this message is open.
unsafe fn fallback(hr: i32) { open_browser(); let t = wide(&format!("{NAME} has opened in your web browser, because Microsoft WebView2 could not start (code {:#x}).\n\nKeep this message open while you study. Choose OK when you have finished.", hr)); MessageBoxW(HWND.load(SeqCst), t.as_ptr(), wide(NAME).as_ptr(), 0x40); DestroyWindow(HWND.load(SeqCst)); }
unsafe fn open_browser() { ShellExecuteW(null_mut(), wide("open").as_ptr(), wide(&SERVER.get().unwrap().url()).as_ptr(), null(), null(), 1); }

extern "system" fn wndproc(h: P, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            0x0005 => { if SPLASH.load(SeqCst) { InvalidateRect(h, null(), 1); } fit(h); return 0; } // size
            PAGE_READY | 0x0113 => { if SPLASH.swap(false, SeqCst) { KillTimer(h, 1); InvalidateRect(h, null(), 1); UpdateWindow(h); fit(h); let c = VIEW.load(SeqCst); if !c.is_null() { com!(c, 12, (i32), 0); } } return 0; } // the page is ready, or has taken too long
            0x0003 => { let c = VIEW.load(SeqCst); if !c.is_null() { com!(c, 23, (),); } } // move
            0x0006 if w & 0xffff != 0 => dress(h), // coming to the front, perhaps from Windows settings
            0x0007 => { let c = VIEW.load(SeqCst); if !c.is_null() { com!(c, 12, (i32), 0); return 0; } } // focus
            0x0014 => { backdrop(h, w as P); return 1; }
            0x001A | LOOK_CHANGED => { dress(h); return 0; } // Windows colours or our own setting changed
            FULL => { fill_screen(h, w != 0); return 0; }
            0x0024 => { let k = GetDpiForWindow(h).max(96) as i32; let p = l as *mut i32; *p.add(6) = 740 * k / 96; *p.add(7) = 600 * k / 96; return 0; } // smallest size
            0x02E0 => { let r = *(l as *const Rect); SetWindowPos(h, null_mut(), r.l, r.t, r.r - r.l, r.b - r.t, 0x14); return 0; } // moved to a screen with other scaling
            0x0016 if w != 0 => SERVER.get().unwrap().save(), // Windows is shutting down
            0x0002 => { let c = VIEW.swap(null_mut(), SeqCst); if !c.is_null() { com!(c, 24, (),); } HWND.store(null_mut(), SeqCst); PostQuitMessage(0); return 0; }
            _ => {}
        } DefWindowProcW(h, m, w, l)
    }
}
fn class(key: &str) -> Vec<u16> { wide(&format!("{NAME}.{key}")) }
/// Is a window already open on this save folder?
pub fn is_open(key: &str) -> bool { unsafe { let m = OpenMutexW(0x0010_0000, 0, class(key).as_ptr()); if m.is_null() { false } else { CloseHandle(m); true } } }
/// Show the window and stay until it is closed. Only one copy runs per save folder.
pub fn run(make: impl FnOnce() -> std::io::Result<Arc<Server>>, key: &str) {
    unsafe {
        let class = class(key); CreateMutexW(null_mut(), 1, class.as_ptr()); if GetLastError() == 183 { let h = FindWindowW(class.as_ptr(), null()); if !h.is_null() { if IsIconic(h) != 0 { ShowWindow(h, 9); } SetForegroundWindow(h); } return; }
        let s = match make() { Ok(s) => s, Err(e) => { MessageBoxW(null_mut(), wide(&format!("{NAME} could not start.\n\n{e}")).as_ptr(), wide(NAME).as_ptr(), 0x10); return; } }; let _ = SERVER.set(s.clone());
        SetProcessDpiAwarenessContext(-4); CoInitializeEx(null_mut(), 2); let inst = GetModuleHandleW(null()); let icon = LoadIconW(inst, 1 as *const u16);
        RegisterClassExW(&WndClass { size: std::mem::size_of::<WndClass>() as u32, style: 0, proc: wndproc, ce: 0, we: 0, inst, icon, cursor: LoadCursorW(null_mut(), 32512 as *const u16), brush: GetStockObject(4), menu: null(), name: class.as_ptr(), small: icon });
        let mut a = Rect::default(); SystemParametersInfoW(48, 0, &mut a as *mut _ as P, 0); let k = GetDpiForSystem().max(96) as i32; let (aw, ah) = (a.r - a.l, a.b - a.t); let (w, hh) = (aw.min((aw * 80 / 100).max(1180 * k / 96)), ah.min((ah * 88 / 100).max(760 * k / 96)));
        let h = CreateWindowExW(0, class.as_ptr(), wide(NAME).as_ptr(), 0x00CF0000 | 0x02000000, a.l + (aw - w) / 2, a.t + (ah - hh) / 2, w, hh, null_mut(), null_mut(), inst, null_mut()); HWND.store(h, SeqCst); dress(h); SetTimer(h, 1, 8000, null_mut()); ShowWindow(h, 1); UpdateWindow(h);
        if let Err(hr) = start_view() { fallback(hr); }
        let mut m: Msg = std::mem::zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); } s.save();
    }
}
