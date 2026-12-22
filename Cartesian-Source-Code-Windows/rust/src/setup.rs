//! Setup. The app is its own installer: a copy of it with "setup" in its file name opens one small window that asks
//! for a few settings and puts the program in place, and "--uninstall" opens the same window to take it away. It is all for the current user, so
//! Windows asks for no password. Progress lives in another folder and is never touched here.
use crate::edition::{FM, NAME, SUBJECT};
use crate::server::{choose, chosen, good_key, Choices};
use crate::win::{attribute, com, flag, from_dll, reg, slot, wide, Guid, Msg, Rect, WndClass, P, THEME};
use std::fs;
use std::io::{Read, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::SeqCst};
use std::sync::Mutex;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const HKCU: P = 0x8000_0001u32 as i32 as isize as P;
#[link(name = "advapi32")] extern "system" { fn RegSetKeyValueW(k: P, sub: *const u16, val: *const u16, kind: u32, data: *const u8, n: u32) -> i32; fn RegDeleteTreeW(k: P, sub: *const u16) -> i32; }
#[link(name = "shell32")] extern "system" { fn SHGetFolderPathW(h: P, id: i32, t: P, f: u32, out: *mut u16) -> i32; fn ShellExecuteW(h: P, op: *const u16, file: *const u16, p: *const u16, d: *const u16, show: i32) -> P; }
#[link(name = "ole32")] extern "system" { fn CoInitializeEx(r: P, f: u32) -> i32; fn CoCreateInstance(c: *const Guid, outer: P, ctx: u32, i: *const Guid, out: *mut P) -> i32; fn CoTaskMemFree(p: P); }

// ---------------------------------------------------------------- what goes where
/// Where everything goes. A trial keeps all of it in one folder, away from a real installation.
pub struct Place { pub dir: PathBuf, /* the save folder */ data: PathBuf, menu: PathBuf, desk: PathBuf, key: String, /* the .msi setups used before 1.6.0 */ family: &'static str, part: &'static str }
fn folder(id: i32) -> PathBuf { let mut b = [0u16; 260]; unsafe { SHGetFolderPathW(null_mut(), id, null_mut(), 0, b.as_mut_ptr()); } PathBuf::from(text(&b)) }
fn text(b: &[u16]) -> String { String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]) }
impl Place {
    pub fn new(trial: Option<PathBuf>) -> Place {
        const ALL: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\";
        match trial {
            Some(t) => Place { dir: t.join("Programs").join(NAME), data: t.join("Data"), menu: t.join("Menu"), desk: t.join("Desktop"), key: format!("{ALL}{NAME} Trial"), family: if FM { "{5D0C7B7E-3C5E-4F0B-9B1B-6A2C5F3E9A11}" } else { "{5D0C7B7E-3C5E-4F0B-9B1B-6A2C5F3E9A10}" }, part: if FM { "{6B1E0A52-0001-4000-8000-00A5F0000001}" } else { "{6B1E0A51-0001-4000-8000-00A5F0000001}" } },
            None => Place { dir: folder(0x1c).join("Programs").join(NAME), data: crate::save_folder(), menu: folder(2), desk: folder(0x10), key: format!("{ALL}{NAME}"), family: if FM { "{E2B64A90-1D7C-4C35-A6F4-9C0D52B7A318}" } else { "{A51D3F0C-7B57-4E56-8E0F-3B6B1D0C9E27}" }, part: if FM { "{D4B7F3A6-0001-4000-8000-00A5F0000001}" } else { "{C3A9D2E4-0001-4000-8000-00A5F0000001}" } },
        }
    }
    fn menu(&self) -> PathBuf { self.menu.join(format!("{NAME}.lnk")) }
    fn desk(&self) -> PathBuf { self.desk.join(format!("{NAME}.lnk")) }
    fn read(&self, k: &str) -> String { let b = reg(&self.key, k); text(&b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()) }
}
/// A copy that is already installed.
#[derive(Clone)] pub struct Found { pub version: String, pub dir: PathBuf, msi: Option<String> }
pub fn found(p: &Place) -> Option<Found> {
    if let Some((msi, version, dir)) = unsafe { old_msi(p) } { return Some(Found { version, dir, msi: Some(msi) }); }
    let (version, dir) = (p.read("DisplayVersion"), PathBuf::from(p.read("InstallLocation"))); if version.is_empty() || !dir.join(format!("{NAME}.exe")).exists() { None } else { Some(Found { version, dir, msi: None }) }
}
macro_rules! dll { ($d:literal, $n:literal, ($($t:ty),*), $($a:expr),*) => {{ let f = from_dll($d, $n); if f.is_null() { -1 } else { let f: extern "system" fn($($t),*) -> i32 = std::mem::transmute(f); f($($a),*) } }} }
/// The product code, version and folder of a copy that an .msi put here.
unsafe fn old_msi(p: &Place) -> Option<(String, String, PathBuf)> {
    let mut id = [0u16; 39]; if dll!("msi.dll", "MsiEnumRelatedProductsW", (*const u16, u32, u32, *mut u16), wide(p.family).as_ptr(), 0, 0, id.as_mut_ptr()) != 0 { return None; }
    let (mut v, mut n) = ([0u16; 40], 40u32); dll!("msi.dll", "MsiGetProductInfoW", (*const u16, *const u16, *mut u16, *mut u32), id.as_ptr(), wide("VersionString").as_ptr(), v.as_mut_ptr(), &mut n);
    let (mut e, mut n) = ([0u16; 1024], 1024u32); dll!("msi.dll", "MsiGetComponentPathW", (*const u16, *const u16, *mut u16, *mut u32), id.as_ptr(), wide(p.part).as_ptr(), e.as_mut_ptr(), &mut n);
    Some((text(&id), text(&v), PathBuf::from(text(&e)).parent().filter(|d| !d.as_os_str().is_empty()).map_or(p.dir.clone(), |d| d.into())))
}
/// Is version a newer than version b?
pub fn newer(a: &str, b: &str) -> bool { let n = |v: &str| v.split('.').map(|x| x.parse().unwrap_or(0)).chain([0; 4]).take(4).collect::<Vec<u32>>(); n(a) > n(b) }

unsafe fn link(at: &Path, exe: &Path) -> bool {
    let id = |a: u32| Guid(a, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]); let (mut l, mut f): (P, P) = (null_mut(), null_mut()); let s = |p: &Path| wide(&p.to_string_lossy());
    if CoCreateInstance(&id(0x21401), null_mut(), 1, &id(0x214f9), &mut l) < 0 || l.is_null() { return false; }
    com!(l, 20, (*const u16), s(exe).as_ptr()); com!(l, 9, (*const u16), s(exe.parent().unwrap_or(exe)).as_ptr()); com!(l, 7, (*const u16), wide(&format!("A-level {SUBJECT} trainer")).as_ptr());
    let ok = com!(l, 0, (*const Guid, *mut P), &id(0x10b), &mut f) >= 0 && { let r = com!(f, 6, (*const u16, i32), s(at).as_ptr(), 1); com!(f, 2, (),); r >= 0 }; com!(l, 2, (),); ok
}
/// Put this program in place, over whatever was there. `step` hears how far it has got, from 0 to 1.
pub fn install(p: &Place, desktop: bool, step: impl Fn(f64)) -> Result<PathBuf, String> {
    let had = found(p); let dir = had.as_ref().map_or(p.dir.clone(), |f| f.dir.clone()); let (exe, new) = (dir.join(format!("{NAME}.exe")), dir.join(format!("{NAME}.new")));
    if exe.exists() && fs::OpenOptions::new().write(true).open(&exe).is_err() { return Err(format!("{NAME} is open. Close it, then try again.")); }
    // the new program first, beside the old one, so that a full disk or a lost connection leaves the old one working
    let copy = || -> std::io::Result<u64> {
        fs::create_dir_all(&dir)?; let mut from = fs::File::open(std::env::current_exe()?)?; let all = from.metadata()?.len(); let mut to = fs::File::create(&new)?; let mut b = vec![0u8; 1 << 20]; let mut done = 0;
        loop { let n = from.read(&mut b)?; if n == 0 { break; } to.write_all(&b[..n])?; done += n as u64; step(done as f64 / all as f64 * 0.9); } to.sync_all()?; Ok(done)
    };
    let size = copy().map_err(|e| { let _ = fs::remove_file(&new); format!("Could not write to {}. {e}", dir.display()) })?;
    if let Some(id) = had.and_then(|f| f.msi) { let r = unsafe { dll!("msi.dll", "MsiSetInternalUI", (u32, P), 2, null_mut()); dll!("msi.dll", "MsiConfigureProductExW", (*const u16, i32, i32, *const u16), wide(&id).as_ptr(), 0, 2, wide("REBOOT=ReallySuppress").as_ptr()) }; if ![0, 1605, 1614, 1641, 3010].contains(&r) { let _ = fs::remove_file(&new); return Err(format!("Windows could not remove the earlier version (code {r}). Nothing was changed.")); } }
    fs::rename(&new, &exe).map_err(|e| { let _ = fs::remove_file(&new); format!("Could not replace {}. {e}", exe.display()) })?;
    for old in ["Uninstall.exe", "first.ini"] { let _ = fs::remove_file(dir.join(old)); } // left by earlier setups
    for d in [&p.menu, &p.desk] { let _ = fs::create_dir_all(d); }
    unsafe { if !link(&p.menu(), &exe) { return Err(format!("{NAME} is installed in {}, but its Start menu shortcut could not be made.", dir.display())); } if desktop { link(&p.desk(), &exe); } else { let _ = fs::remove_file(p.desk()); } }
    let e = exe.to_string_lossy().to_string(); let set = |k: &str, kind: u32, d: Vec<u8>| unsafe { RegSetKeyValueW(HKCU, wide(&p.key).as_ptr(), wide(k).as_ptr(), kind, d.as_ptr(), d.len() as u32) };
    for (k, v) in [("DisplayName", NAME.to_string()), ("DisplayVersion", VERSION.into()), ("Publisher", "Asymptote".into()), ("DisplayIcon", e.clone()), ("InstallLocation", dir.to_string_lossy().into()), ("UninstallString", format!("\"{e}\" --uninstall")), ("QuietUninstallString", format!("\"{e}\" --uninstall --quiet"))] { set(k, 1, wide(&v).iter().flat_map(|c| c.to_le_bytes()).collect()); }
    for (k, v) in [("EstimatedSize", (size / 1024) as u32), ("NoModify", 1), ("NoRepair", 1)] { set(k, 4, v.to_le_bytes().to_vec()); }
    step(1.0); Ok(exe)
}
/// Take away the shortcuts and Windows' own record of the app. The program is running this, so `sweep` deletes it afterwards.
pub fn remove(p: &Place) -> Result<PathBuf, String> {
    let dir = found(p).map_or_else(|| p.dir.clone(), |f| f.dir); for f in [p.menu(), p.desk(), dir.join("first.ini")] { let _ = fs::remove_file(f); }
    unsafe { RegDeleteTreeW(HKCU, wide(&p.key).as_ptr()); } Ok(dir.join(format!("{NAME}.exe")))
}
/// Delete the program a moment after this one has closed, and its folder if nothing else is in it.
fn sweep(exe: &Path) {
    let Some(dir) = exe.parent() else { return }; let name = dir.file_name().unwrap_or_default().to_string_lossy().to_string();
    let _ = std::process::Command::new("cmd.exe").raw_arg(format!("/d /c ping -n 3 127.0.0.1 >nul & del /f /q \"{NAME}.exe\" & cd .. & rd \"{name}\"")).current_dir(dir).creation_flags(0x0800_0000).spawn();
}

// ---------------------------------------------------------------- the window
#[repr(C)] struct Paint { dc: P, erase: i32, r: Rect, more: [u32; 10] }
#[repr(C)] struct DrawItem { kind: u32, id: u32, item: u32, action: u32, state: u32, hwnd: P, dc: P, r: Rect, data: usize }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Pt { x: f32, y: f32 }
#[repr(C)] #[derive(Clone, Copy, Default)] struct Point { x: i32, y: i32 }
#[link(name = "user32")] extern "system" {
    fn RegisterClassExW(c: *const WndClass) -> u16; fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: P, menu: P, inst: P, param: P) -> P; fn DefWindowProcW(h: P, m: u32, w: usize, l: isize) -> isize; fn GetMessageW(m: *mut Msg, h: P, a: u32, b: u32) -> i32; fn TranslateMessage(m: *const Msg) -> i32; fn DispatchMessageW(m: *const Msg) -> isize; fn PostQuitMessage(c: i32); fn PostMessageW(h: P, m: u32, w: usize, l: isize) -> i32; fn DestroyWindow(h: P) -> i32;
    fn ShowWindow(h: P, c: i32) -> i32; fn SetWindowPos(h: P, after: P, x: i32, y: i32, w: i32, hh: i32, f: u32) -> i32; fn LoadIconW(i: P, n: *const u16) -> P; fn LoadCursorW(i: P, n: *const u16) -> P; fn SystemParametersInfoW(a: u32, b: u32, p: P, f: u32) -> i32; fn SetProcessDpiAwarenessContext(c: isize) -> i32; fn GetDpiForSystem() -> u32; fn InvalidateRect(h: P, r: *const Rect, erase: i32) -> i32; fn SetTimer(h: P, id: usize, ms: u32, f: P) -> usize;
    fn BeginPaint(h: P, p: *mut Paint) -> P; fn EndPaint(h: P, p: *const Paint) -> i32; fn GetClientRect(h: P, r: *mut Rect) -> i32; fn SetWindowTextW(h: P, t: *const u16) -> i32; fn SetFocus(h: P) -> P; fn IsDialogMessageW(h: P, m: *mut Msg) -> i32; fn GetCursorPos(p: *mut Point) -> i32; fn WindowFromPoint(p: Point) -> P; fn GetDlgItem(h: P, id: i32) -> P; fn GetDlgCtrlID(h: P) -> i32; fn GetFocus() -> P; fn GetWindowTextW(h: P, t: *mut u16, n: i32) -> i32; fn SendMessageW(h: P, m: u32, w: usize, l: isize) -> isize;
}
#[link(name = "gdi32")] extern "system" { fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, set: u32, out: u32, clip: u32, q: u32, pitch: u32, face: *const u16) -> P; fn GetStockObject(i: i32) -> P; fn SetDCBrushColor(d: P, c: u32) -> u32; fn SetTextColor(d: P, c: u32) -> u32; fn SetBkColor(d: P, c: u32) -> u32; fn CreateCompatibleDC(d: P) -> P; fn CreateCompatibleBitmap(d: P, w: i32, h: i32) -> P; fn SelectObject(d: P, o: P) -> P; fn DeleteObject(o: P) -> i32; fn DeleteDC(d: P) -> i32; fn BitBlt(d: P, x: i32, y: i32, w: i32, h: i32, s: P, sx: i32, sy: i32, op: u32) -> i32; }
#[link(name = "kernel32")] extern "system" { fn GetModuleHandleW(n: *const u16) -> P; }

const W: f32 = 440.0; const H: f32 = 372.0; const EDGE: f32 = 32.0; const FOOT: f32 = 304.0;
const MAIN: i32 = 1; const CLOSE: i32 = 2; const BACK: i32 = 4; // 1 and 2 are what Enter and Esc press
const DESK: i32 = 3; const MUSIC: i32 = 5; const LINK: i32 = 6; const MOVE: i32 = 7; const NAMED: i32 = 20; const KEY: i32 = 21;
/// The choices of which one is picked: number, setting, words, left edge and width.
const PICKS: [(i32, &str, &str, f32, f32); 5] = [(10, "A2", if FM { "A-level (9FM0)" } else { "A-level (9MA0)" }, 0.0, 142.0), (11, "AS", if FM { "AS (8FM0)" } else { "AS (8MA0)" }, 150.0, 112.0), (12, "system", "Match Windows", 0.0, 136.0), (13, "light", "Light", 144.0, 76.0), (14, "dark", "Dark", 228.0, 76.0)];
const FINISHED: u32 = 0x8001;
#[derive(Clone, Copy, PartialEq)] enum Stage { Ready, You, More, Busy, Done, Trouble }
struct Ui { stage: Stage, removing: bool, fresh: bool, desktop: bool, say: String, act: String, hint: String, at: f32, exe: PathBuf, dir: PathBuf, set: Choices, trial: Option<PathBuf>, k: f32, dark: bool, hover: i32 }
static UI: Mutex<Option<Ui>> = Mutex::new(None);
static STEP: AtomicU32 = AtomicU32::new(0);
static FACES: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
struct Ink { paper: u32, ink: u32, soft: u32, dash: u32, curve: u32, spark: u32, main: u32, on: u32, quiet: u32 }
fn ink(dark: bool) -> Ink {
    let c = |v: [u32; 9]| { let v = v.map(|x| x | 0xff00_0000); Ink { paper: v[0], ink: v[1], soft: v[2], dash: v[3], curve: v[4], spark: v[5], main: v[6], on: v[7], quiet: v[8] } };
    match (FM, dark) {
        (false, false) => c([0xf3f6fa, 0x16325c, 0x55657f, 0x9db4d4, 0x2a62c4, 0xe0a800, 0x16325c, 0xffffff, 0xe1e8f2]), (false, true) => c([0x111723, 0xe8eef8, 0x9aa8bf, 0x4a5f82, 0xffd640, 0xffffff, 0xffd640, 0x16202f, 0x222c3d]),
        (true, false) => c([0xeef6f1, 0x0c4a34, 0x4d6a5e, 0x9cc4b1, 0x12805a, 0xd9a520, 0x0c4a34, 0xffffff, 0xdcebe3]), (true, true) => c([0x0a1a13, 0xe6f3ec, 0x93ad9f, 0x3f6654, 0xffd166, 0xffffff, 0xffd166, 0x0a1a13, 0x183026]),
    }
}
macro_rules! gp { ($n:literal, ($($t:ty),*), $($a:expr),*) => { dll!("gdiplus.dll", $n, ($($t),*), $($a),*) } }
/// Smooth drawing on a device context, measured in the window's own units.
struct Pad(P);
impl Drop for Pad { fn drop(&mut self) { unsafe { gp!("GdipDeleteGraphics", (P), self.0); } } }
impl Pad {
    unsafe fn new(dc: P, k: f32) -> Pad { let mut g: P = null_mut(); gp!("GdipCreateFromHDC", (P, *mut P), dc, &mut g); gp!("GdipSetSmoothingMode", (P, i32), g, 4); gp!("GdipSetTextRenderingHint", (P, i32), g, 4); gp!("GdipScaleWorldTransform", (P, f32, f32, i32), g, k, k, 0); Pad(g) }
    unsafe fn clear(&self, c: u32) { gp!("GdipGraphicsClear", (P, u32), self.0, c); }
    unsafe fn line(&self, c: u32, w: f32, dash: &[f32], p: &[Pt]) { let mut n: P = null_mut(); gp!("GdipCreatePen1", (u32, f32, i32, *mut P), c, w, 0, &mut n); gp!("GdipSetPenLineCap197819", (P, i32, i32, i32), n, 2, 2, 0); gp!("GdipSetPenLineJoin", (P, i32), n, 2); if !dash.is_empty() { gp!("GdipSetPenDashArray", (P, *const f32, i32), n, dash.as_ptr(), dash.len() as i32); } gp!("GdipDrawLines", (P, P, *const Pt, i32), self.0, n, p.as_ptr(), p.len() as i32); gp!("GdipDeletePen", (P), n); }
    unsafe fn dot(&self, c: u32, x: f32, y: f32, r: f32) { let b = brush(c); gp!("GdipFillEllipse", (P, P, f32, f32, f32, f32), self.0, b, x - r, y - r, r * 2.0, r * 2.0); gp!("GdipDeleteBrush", (P), b); }
    /// A shape with round ends, filled, or outlined when `w` is not 0.
    unsafe fn pill(&self, c: u32, x: f32, y: f32, ww: f32, h: f32, w: f32) { let mut p: P = null_mut(); gp!("GdipCreatePath", (i32, *mut P), 0, &mut p); gp!("GdipAddPathArc", (P, f32, f32, f32, f32, f32, f32), p, x, y, h, h, 90.0, 180.0); gp!("GdipAddPathArc", (P, f32, f32, f32, f32, f32, f32), p, x + ww - h, y, h, h, 270.0, 180.0); gp!("GdipClosePathFigure", (P), p); if w == 0.0 { let b = brush(c); gp!("GdipFillPath", (P, P, P), self.0, b, p); gp!("GdipDeleteBrush", (P), b); } else { let mut n: P = null_mut(); gp!("GdipCreatePen1", (u32, f32, i32, *mut P), c, w, 0, &mut n); gp!("GdipDrawPath", (P, P, P), self.0, n, p); gp!("GdipDeletePen", (P), n); } gp!("GdipDeletePath", (P), p); }
    /// Words in face 0 (the app's own) or 1 (the system's), centred in the box or starting at its left.
    unsafe fn say(&self, t: &str, face: usize, px: f32, c: u32, r: [f32; 4], middle: bool) { let (mut f, mut s): (P, P) = (null_mut(), null_mut()); gp!("GdipCreateFont", (P, f32, i32, i32, *mut P), FACES[face].load(SeqCst) as P, px, 0, 0, &mut f); gp!("GdipCreateStringFormat", (i32, u16, *mut P), 0, 0, &mut s); if middle { gp!("GdipSetStringFormatAlign", (P, i32), s, 1); gp!("GdipSetStringFormatLineAlign", (P, i32), s, 1); } let b = brush(c); let w = wide(t); gp!("GdipDrawString", (P, *const u16, i32, P, *const [f32; 4], P, P), self.0, w.as_ptr(), -1, f, &r, s, b); gp!("GdipDeleteBrush", (P), b); gp!("GdipDeleteStringFormat", (P), s); gp!("GdipDeleteFont", (P), f); }
}
unsafe fn brush(c: u32) -> P { let mut b: P = null_mut(); gp!("GdipCreateSolidFill", (u32, *mut P), c, &mut b); b }
unsafe fn load_faces() {
    #[repr(C)] struct Start { v: u32, cb: P, a: i32, b: i32 } let mut t = 0usize; gp!("GdiplusStartup", (*mut usize, *const Start, P), &mut t, &Start { v: 1, cb: null_mut(), a: 0, b: 0 }, null_mut());
    let (mut set, mut own, mut n): (P, P, i32) = (null_mut(), null_mut(), 0); if let Some(f) = crate::server::FILES.iter().find(|f| f.0.ends_with("math.ttf")) { gp!("GdipNewPrivateFontCollection", (*mut P), &mut set); gp!("GdipPrivateAddMemoryFont", (P, *const u8, i32), set, f.2.as_ptr(), f.2.len() as i32); gp!("GdipGetFontCollectionFamilyList", (P, i32, *mut P, *mut i32), set, 1, &mut own, &mut n); }
    let mut sys: P = null_mut(); for f in ["Bahnschrift", "Segoe UI"] { if gp!("GdipCreateFontFamilyFromName", (*const u16, P, *mut P), wide(f).as_ptr(), null_mut(), &mut sys) == 0 { break; } } FACES[0].store(if own.is_null() { sys } else { own } as usize, SeqCst); FACES[1].store(sys as usize, SeqCst);
}

/// How far across the curve is drawn: a taste of it at first, all of it when finished.
fn aim(u: &Ui) -> f32 { match u.stage { Stage::Ready | Stage::You | Stage::More | Stage::Trouble => 0.34, Stage::Busy => 0.34 + 0.6 * STEP.load(SeqCst) as f32 / 1000.0, Stage::Done => 1.0 } }
unsafe fn scene(u: &Ui, dc: P) {
    let (c, g) = (ink(u.dark), Pad::new(dc, u.k)); g.clear(c.paper); let wide = W - 2.0 * EDGE; let left = EDGE - 3.0;
    let label = |t: &str, y: f32| g.say(t, 1, 13.0, c.soft, [left, y, wide, 22.0], false); let field = |y: f32, id: i32| { g.pill(c.quiet, EDGE - 2.0, y, wide + 4.0, 36.0, 0.0); if GetDlgCtrlID(GetFocus()) == id { g.pill(c.curve, EDGE - 2.0, y, wide + 4.0, 36.0, 1.4); } };
    match u.stage {
        Stage::You => { g.say("About you", 0, 28.0, c.ink, [EDGE - 6.0, -10.0, W, 90.0], false); label("Name or nickname", 74.0); field(94.0, NAMED); label("Course", 142.0); label("Colours", 202.0); }
        Stage::More => {
            g.say("Marking and folder", 0, 28.0, c.ink, [EDGE - 6.0, -10.0, W, 90.0], false); if u.set.account { label("Gemini key", 74.0); g.say("Yours is kept in your account. You can change it in the app, under Settings.", 1, 13.0, c.ink, [left, 96.0, wide, 60.0], false); } else { label("Gemini key, if you have one", 74.0); field(94.0, KEY); let bad = !u.hint.is_empty(); g.say(if bad { &u.hint } else { "Gemini can mark written answers. They go to Google, so leave out anything personal. The key is locked to your Windows account." }, 1, 12.5, if bad { c.ink } else { c.soft }, [left, 136.0, wide + 6.0, 56.0], false); }
            label("Folder", 202.0); g.say(&short(&u.dir.to_string_lossy(), if u.fresh { 40 } else { 52 }), 1, 13.0, c.ink, [left, 222.0, wide, 22.0], false);
        }
        _ => {
            let (low, high) = (228.0f32, 156.0f32); g.say(NAME, 0, 46.0, c.ink, [EDGE - 9.0, 2.0, W, 140.0], false);
            if FM { g.line(c.dash, 1.2, &[], &[Pt { x: 0.0, y: 192.0 }, Pt { x: W, y: 192.0 }]); } else { g.line(c.dash, 1.4, &[5.0, 5.0], &[Pt { x: 0.0, y: high }, Pt { x: W, y: high }]); }
            let y = |t: f32| if FM { let v = 2.5 * t - 1.25; low + (high - low) * (0.5 + 0.62 * (v * v * v - v)) } else { high + 5.0 + (low - high) * (-4.6 * t).exp() };
            let p: Vec<Pt> = (0..=90).map(|i| { let t = u.at * i as f32 / 90.0; Pt { x: W * t, y: y(t) } }).collect(); g.line(c.curve, 3.2, &[], &p); if u.at < 0.99 { let e = p[90]; g.dot(c.spark, e.x, e.y, 5.5); }
            g.say(&u.say, 1, 14.0, c.soft, [left, 248.0, wide + 6.0, 54.0], false);
        }
    }
}
/// A long path with its middle left out.
fn short(p: &str, n: usize) -> String { let c: Vec<char> = p.chars().collect(); if c.len() <= n { p.into() } else { format!("{}\u{2026}{}", c[..10].iter().collect::<String>(), c[c.len() - (n - 11)..].iter().collect::<String>()) } }
/// The words on the main button and on the quieter one beside it.
fn words(u: &Ui) -> (String, &'static str) {
    match u.stage {
        Stage::Ready if u.removing => (u.act.clone(), ""), Stage::Ready if u.fresh => ("Set up".into(), "Just install"), Stage::Ready => (u.act.clone(), "Settings"), Stage::You => ("Next".into(), "Back"), Stage::More => (u.act.clone(), "Back"), Stage::Busy => (String::new(), ""),
        Stage::Done => (if u.removing { "Close".into() } else { format!("Open {NAME}") }, ""), Stage::Trouble => ("Try again".into(), if u.removing { "" } else { "Settings" }),
    }
}
fn picked(u: &Ui, id: i32) -> bool { PICKS.iter().any(|p| p.0 == id && (p.1 == u.set.course || p.1 == u.set.look)) }
unsafe fn control(u: &Ui, d: &DrawItem) {
    let (c, g) = (ink(u.dark), Pad::new(d.dc, u.k)); let (w, h) = ((d.r.r - d.r.l) as f32 / u.k, (d.r.b - d.r.t) as f32 / u.k); let id = d.id as i32; let over = u.hover == id; let inset = if d.state & 1 != 0 { 1.5 } else { 0.0 }; g.clear(c.paper);
    let round = |fill: u32| g.pill(fill, 2.0 + inset, 2.0 + inset, w - 4.0 - 2.0 * inset, h - 4.0 - 2.0 * inset, 0.0); let text = |t: &str, px: f32, k: u32| g.say(t, 1, px, k, [0.0, 1.0, w, h], true);
    let switch = |on: bool, t: &str| { let y = h / 2.0 - 8.0; g.pill(if on { c.main } else { c.dash }, 2.0, y, 28.0, 16.0, 0.0); g.dot(if on { c.on } else { c.paper }, if on { 22.0 } else { 10.0 }, h / 2.0, 5.0); g.say(t, 1, 14.0, if over { c.ink } else { c.soft }, [36.0, h / 2.0 - 7.5, w - 36.0, 24.0], false); };
    match id {
        MAIN => { round(if over { mix(c.main, c.paper, 0.12) } else { c.main }); text(&words(u).0, 15.0, c.on); }
        BACK => { if over { round(c.quiet); } text(words(u).1, 15.0, if over { c.ink } else { c.soft }); }
        LINK | MOVE => { if over { round(c.quiet); } text(if id == LINK { "Get a free key" } else { "Change" }, 13.0, c.curve); }
        CLOSE => { if over { g.pill(c.quiet, 1.0, 1.0, w - 2.0, h - 2.0, 0.0); } let (a, b) = (w * 0.36, w * 0.64); for l in [[Pt { x: a, y: a }, Pt { x: b, y: b }], [Pt { x: a, y: b }, Pt { x: b, y: a }]] { g.line(if over { c.ink } else { c.soft }, 1.4, &[], &l); } }
        DESK => switch(u.desktop, "Desktop shortcut"), MUSIC => switch(u.set.music, "Lo-fi music while I study"),
        _ => { let on = picked(u, id); round(if on { c.main } else if over { mix(c.quiet, c.dash, 0.3) } else { c.quiet }); text(PICKS.iter().find(|p| p.0 == id).map_or("", |p| p.2), 13.5, if on { c.on } else { c.ink }); }
    }
    if d.state & 0x210 == 0x10 { g.pill(c.curve, 0.8, 0.8, w - 1.6, h - 1.6, 1.4); } // only while the keyboard is in use
}
fn mix(a: u32, b: u32, t: f32) -> u32 { (0..4).fold(0, |s, i| { let (x, y) = ((a >> (i * 8) & 255) as f32, (b >> (i * 8) & 255) as f32); s | ((x + (y - x) * t) as u32) << (i * 8) }) }

fn with<R>(f: impl FnOnce(&mut Ui) -> R) -> Option<R> { UI.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(f) }
/// Match the buttons and the words to where things have got to.
unsafe fn show(h: P) {
    let Some((stage, k, (main, back), title, own, account, fresh)) = with(|u| (u.stage, u.k, words(u), format!("{NAME} setup. {}", match u.stage { Stage::You => "About you", Stage::More => "Marking and folder", _ => &u.say }), !u.removing, u.set.account, u.fresh)) else { return };
    let px = |v: f32| (v * k) as i32; let long = |t: &str| 40.0 + 8.2 * t.chars().count() as f32; let w = 4.0 + long(&main); SetWindowTextW(h, wide(&title).as_ptr()); for (id, t, x, w) in [(MAIN, main.as_str(), EDGE - 2.0, w), (BACK, back, EDGE + w + 4.0, long(back))] { let b = GetDlgItem(h, id); SetWindowTextW(b, wide(t).as_ptr()); SetWindowPos(b, null_mut(), px(x), px(FOOT), px(w), px(38.0), 0x14); }
    for id in [MAIN, BACK, DESK, MUSIC, LINK, MOVE, NAMED, KEY].into_iter().chain(PICKS.iter().map(|p| p.0)) {
        let on = match id { MAIN => stage != Stage::Busy, BACK => !back.is_empty(), DESK => stage == Stage::More, MOVE => stage == Stage::More && fresh, LINK | KEY => stage == Stage::More && !account, _ => stage == Stage::You } && (own || id == MAIN); let c = GetDlgItem(h, id); ShowWindow(c, if on { 5 } else { 0 });
    }
    if stage != Stage::Busy { SetFocus(GetDlgItem(h, match stage { Stage::You => NAMED, Stage::More if !account => KEY, _ => MAIN })); } paint(h);
}
unsafe fn paint(h: P) { InvalidateRect(h, null(), 0); for id in [MAIN, CLOSE, BACK, DESK, MUSIC, LINK, MOVE, NAMED, KEY].into_iter().chain(PICKS.iter().map(|p| p.0)) { InvalidateRect(GetDlgItem(h, id), null(), 1); } }
unsafe fn typed(h: P, id: i32) -> String { let mut b = [0u16; 256]; GetWindowTextW(GetDlgItem(h, id), b.as_mut_ptr(), 256); text(&b).trim().to_string() }
unsafe fn turn(h: P, to: Stage) { with(|u| { u.stage = to; u.hint.clear(); }); show(h); }
/// What a button does.
unsafe fn press(h: P, id: i32) {
    let Some((stage, removing, fresh, exe, trial, k)) = with(|u| (u.stage, u.removing, u.fresh, u.exe.clone(), u.trial.clone(), u.k)) else { return };
    match (id, stage) {
        (CLOSE, _) => { PostMessageW(h, 0x0010, 0, 0); } (_, Stage::Busy) => {}
        (MAIN, Stage::Done) => { if !removing { let mut c = std::process::Command::new(&exe); if trial.is_some() { c.arg("--data").arg(Place::new(trial).data); } let _ = c.current_dir(exe.parent().unwrap_or(&exe)).spawn(); } DestroyWindow(h); }
        (MAIN, Stage::Ready) if fresh && !removing => turn(h, Stage::You), (MAIN, Stage::You) => turn(h, Stage::More), (BACK, Stage::You) => turn(h, Stage::Ready), (BACK, Stage::More) => turn(h, Stage::You), (BACK, Stage::Ready | Stage::Trouble) if !fresh || stage == Stage::Trouble => turn(h, Stage::You), (MAIN | BACK, _) => start(h),
        (DESK | MUSIC, _) => { let on = with(|u| { let v = if id == DESK { &mut u.desktop } else { &mut u.set.music }; *v = !*v; *v }).unwrap_or(true); let b = GetDlgItem(h, id); SetWindowTextW(b, wide(&format!("{}, {}", if id == DESK { "Desktop shortcut" } else { "Lo-fi music while I study" }, if on { "on" } else { "off" })).as_ptr()); InvalidateRect(b, null(), 0); }
        (LINK, _) => { ShellExecuteW(h, null(), wide("https://aistudio.google.com/apikey").as_ptr(), null(), null(), 5); }
        (MOVE, _) => if let Some(d) = pick_folder(h) { with(|u| u.dir = if d.file_name().map_or(false, |n| n.eq_ignore_ascii_case(NAME)) { d } else { d.join(NAME) }); paint(h); },
        _ => if let Some(p) = PICKS.iter().find(|p| p.0 == id) { with(|u| { if id < 12 { u.set.course = p.1.into(); } else { u.set.look = p.1.into(); u.dark = is_dark(p.1); } }); name_picks(h); fonts(h, k); paint(h); },
    }
}
fn is_dark(look: &str) -> bool { match look { "dark" => true, "light" => false, _ => !flag(THEME, "AppsUseLightTheme", true) } }
/// Say aloud which choice is on, for a screen reader.
unsafe fn name_picks(h: P) { for p in PICKS { let on = with(|u| picked(u, p.0)).unwrap_or(false); SetWindowTextW(GetDlgItem(h, p.0), wide(&format!("{}{}", p.2, if on { ", chosen" } else { "" })).as_ptr()); } }
unsafe fn fonts(h: P, k: f32) { static F: AtomicUsize = AtomicUsize::new(0); if F.load(SeqCst) == 0 { F.store(CreateFontW(-(15.0 * k) as i32, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, wide("Bahnschrift").as_ptr()) as usize, SeqCst); } for id in [NAMED, KEY] { SendMessageW(GetDlgItem(h, id), 0x30, F.load(SeqCst), 1); } }
/// Windows' own window for choosing a folder.
unsafe fn pick_folder(h: P) -> Option<PathBuf> {
    let (mut d, mut i, mut t): (P, P, *mut u16) = (null_mut(), null_mut(), null_mut()); if CoCreateInstance(&Guid(0xDC1C5A9C, 0xE88A, 0x4DDE, [0xA5, 0xA1, 0x60, 0xF8, 0x2A, 0x20, 0xAE, 0xF7]), null_mut(), 1, &Guid(0xD57C7288, 0xD4AD, 0x4768, [0xBE, 0x02, 0x9D, 0x96, 0x95, 0x32, 0xD9, 0x60]), &mut d) < 0 || d.is_null() { return None; }
    com!(d, 9, (u32), 0x60); let mut out = None; // folders only, and only real ones
    if com!(d, 3, (P), h) >= 0 && com!(d, 20, (*mut P), &mut i) >= 0 && !i.is_null() { if com!(i, 5, (u32, *mut *mut u16), 0x8005_8000, &mut t) >= 0 && !t.is_null() { let n = (0..).take_while(|n| *t.add(*n) != 0).count(); out = Some(PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(t, n)))); CoTaskMemFree(t as P); } com!(i, 2, (),); } com!(d, 2, (),); out
}
/// Everything the window decided, handed to the thread that does the work.
struct Job { removing: bool, desktop: bool, trial: Option<PathBuf>, dir: Option<PathBuf>, set: Option<(Choices, String)> }
unsafe fn start(h: P) {
    let (name, key) = (typed(h, NAMED), typed(h, KEY)); if !key.is_empty() && !good_key(&key) { with(|u| { u.stage = Stage::More; u.hint = "That does not look like a Gemini key. Check it, or clear the box to go on without one.".into(); }); show(h); return; }
    let Some(j) = with(|u| { u.stage = Stage::Busy; u.say = if u.removing { "Removing" } else { "Installing" }.into(); u.set.name = name; Job { removing: u.removing, desktop: u.desktop, trial: u.trial.clone(), dir: Some(u.dir.clone()).filter(|_| u.fresh), set: Some((u.set.clone(), key)).filter(|_| !u.removing) } }) else { return };
    STEP.store(0, SeqCst); show(h); let at = h as usize; std::thread::spawn(move || {
        let removing = j.removing; let r = go(j, |s| STEP.store((s * 1000.0) as u32, SeqCst)); with(|u| match r { Ok(e) => { u.stage = Stage::Done; u.exe = e; u.say = if removing { "Removed. Your progress is still on this computer.".into() } else if u.set.name.is_empty() { "Ready. It is in your Start menu.".into() } else { format!("Ready, {}. It is in your Start menu.", u.set.name) }; } Err(e) => { u.stage = Stage::Trouble; u.say = e; } }); PostMessageW(at as P, FINISHED, 0, 0);
    });
}
fn go(j: Job, step: impl Fn(f64)) -> Result<PathBuf, String> {
    unsafe { CoInitializeEx(null_mut(), 2); } let mut p = Place::new(j.trial); if crate::win::is_open(&crate::save_key(&p.data)) { return Err(format!("{NAME} is open. Close it, then try again.")); } if let Some(d) = j.dir { p.dir = d; }
    if j.removing { return remove(&p); } let exe = install(&p, j.desktop, step)?; if let Some((set, key)) = j.set { choose(&p.data, &set, &key).map_err(|e| format!("{NAME} is installed, but your settings could not be saved. {e}"))?; } Ok(exe)
}
extern "system" fn wndproc(h: P, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            0x000F => { let mut p: Paint = std::mem::zeroed(); let dc = BeginPaint(h, &mut p); let mut r = Rect::default(); GetClientRect(h, &mut r); let mem = CreateCompatibleDC(dc); let bmp = CreateCompatibleBitmap(dc, r.r, r.b); let was = SelectObject(mem, bmp); with(|u| scene(u, mem)); BitBlt(dc, 0, 0, r.r, r.b, mem, 0, 0, 0x00CC0020); SelectObject(mem, was); DeleteObject(bmp); DeleteDC(mem); EndPaint(h, &p); return 0; }
            0x0014 => return 1,
            0x002B => { let d = &*(l as *const DrawItem); with(|u| control(u, d)); return 1; }
            0x0133 => { let c = with(|u| ink(u.dark)).unwrap_or(ink(false)); let bgr = |c: u32| (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff; let dc = w as P; SetTextColor(dc, bgr(c.ink)); SetBkColor(dc, bgr(c.quiet)); SetDCBrushColor(dc, bgr(c.quiet)); return GetStockObject(18) as isize; } // the boxes to type in
            0x0400 => { let id = GetDlgCtrlID(GetFocus()); return 0x534B_0000 | if [CLOSE, BACK, LINK, MOVE].contains(&id) { id } else { MAIN } as isize; } // what Enter presses
            0x0084 => { let r = DefWindowProcW(h, m, w, l); return if r == 1 { 2 } else { r }; } // drag it by anywhere empty
            0x0113 => { // the curve moves, and buttons notice the pointer
                let mut p = Point::default(); GetCursorPos(&mut p); let on = WindowFromPoint(p); let over = [MAIN, CLOSE, BACK, DESK, MUSIC, LINK, MOVE].into_iter().chain(PICKS.iter().map(|p| p.0)).find(|i| on == GetDlgItem(h, *i)).unwrap_or(0);
                if let Some((moved, was)) = with(|u| { let gap = aim(u) - u.at; let moved = gap.abs() > 0.0005; if moved { u.at += gap * 0.09; } (moved && !matches!(u.stage, Stage::You | Stage::More), std::mem::replace(&mut u.hover, over)) }) { if moved { InvalidateRect(h, null(), 0); } if was != over { for i in [was, over] { if i > 0 { InvalidateRect(GetDlgItem(h, i), null(), 0); } } } } return 0;
            }
            0x0007 => { SetFocus(GetDlgItem(h, MAIN)); return 0; }
            0x0111 => { let (id, what) = ((w & 0xffff) as i32, w >> 16 & 0xffff); if id == NAMED || id == KEY { if what == 0x100 || what == 0x200 { InvalidateRect(h, null(), 0); } } else if what == 0 || what == 5 { press(h, id); } return 0; }
            0x0010 => { if with(|u| u.stage != Stage::Busy) != Some(false) { DestroyWindow(h); } return 0; } // not halfway through
            FINISHED => { show(h); return 0; }
            0x0002 => { PostQuitMessage(0); return 0; }
            _ => {}
        } DefWindowProcW(h, m, w, l)
    }
}
/// Run setup. `quiet` shows no window, and says how it went through the exit code.
pub fn run(removing: bool, quiet: bool, trial: Option<PathBuf>) -> i32 {
    let had = found(&Place::new(trial.clone()));
    if quiet { let desk = had.is_none() || Place::new(trial.clone()).desk().exists(); return match go(Job { removing, desktop: desk, trial, dir: None, set: None }, |_| ()) { Ok(e) => { if removing { sweep(&e); } 0 } Err(_) => 1 }; }
    let size = std::env::current_exe().and_then(fs::metadata).map_or(0, |m| m.len() >> 20); let old = had.as_ref().map_or(false, |f| newer(&f.version, VERSION));
    let (say, act) = match &had {
        _ if removing => ("Your progress stays on this computer, in case you come back.".into(), "Remove".into()),
        Some(f) if old => (format!("Version {} is already here, and it is newer than this one.", f.version), format!("Open {NAME}")), Some(f) if f.version == VERSION => (format!("Version {VERSION} is already here."), "Reinstall".into()),
        Some(f) => (format!("Version {} becomes {VERSION}. Your progress stays as it is.", f.version), "Update".into()), None => (format!("Version {VERSION}. {size} MB, most of it music."), "Install".into()),
    };
    let place = Place::new(trial.clone()); let (fresh, desktop) = (had.is_none(), had.is_none() || place.desk().exists()); let dir = had.as_ref().map_or(place.dir.clone(), |f| f.dir.clone()); let set = chosen(&place.data); let exe = had.map_or(PathBuf::new(), |f| f.dir.join(format!("{NAME}.exe")));
    unsafe {
        SetProcessDpiAwarenessContext(-4); CoInitializeEx(null_mut(), 2); load_faces(); let k = GetDpiForSystem().max(96) as f32 / 96.0; let dark = is_dark(&set.look); let name = set.name.clone(); let music = if set.music { "on" } else { "off" };
        *UI.lock().unwrap_or_else(|e| e.into_inner()) = Some(Ui { stage: if old && !removing { Stage::Done } else { Stage::Ready }, removing, fresh, desktop, say, act, hint: String::new(), at: 0.0, exe, dir, set, trial, k, dark, hover: 0 });
        let inst = GetModuleHandleW(null()); let icon = LoadIconW(inst, 1 as *const u16); let class = wide(&format!("{NAME}.setup"));
        RegisterClassExW(&WndClass { size: std::mem::size_of::<WndClass>() as u32, style: 0x20000, proc: wndproc, ce: 0, we: 0, inst, icon, cursor: LoadCursorW(null_mut(), 32512 as *const u16), brush: null_mut(), menu: null(), name: class.as_ptr(), small: icon });
        let mut a = Rect::default(); SystemParametersInfoW(48, 0, &mut a as *mut _ as P, 0); let (w, hh) = ((W * k) as i32, (H * k) as i32); let px = |v: f32| (v * k) as i32;
        let h = CreateWindowExW(0x40000, class.as_ptr(), wide(NAME).as_ptr(), 0x820A_0000, (a.l + a.r - w) / 2, (a.t + a.b - hh) / 2, w, hh, null_mut(), null_mut(), inst, null_mut()); attribute(h, 33, 2); // round corners
        // made in the order that Tab visits them
        let make = |class: &str, style: u32, id: i32, t: &str, x: f32, y: f32, w: f32, hh: f32| CreateWindowExW(0, wide(class).as_ptr(), wide(t).as_ptr(), 0x4001_0000 | style, px(x), px(y), px(w), px(hh), h, id as usize as P, inst, null_mut()); let button = |id, t: &str, x, y, w, hh| { make("BUTTON", 0xB, id, t, x, y, w, hh); };
        make("EDIT", 0x80, NAMED, &name, EDGE + 14.0, 103.0, W - 2.0 * EDGE - 28.0, 20.0); for p in PICKS { button(p.0, p.2, EDGE - 2.0 + p.3, if p.0 < 12 { 160.0 } else { 220.0 }, p.4, 34.0); } button(MUSIC, &format!("Lo-fi music while I study, {music}"), EDGE - 2.0, 264.0, 230.0, 30.0);
        button(LINK, "Get a free key", W - EDGE - 104.0, 68.0, 108.0, 26.0); make("EDIT", 0xA0, KEY, "", EDGE + 14.0, 103.0, W - 2.0 * EDGE - 28.0, 20.0); button(MOVE, "Change the folder", W - EDGE - 72.0, 216.0, 76.0, 28.0); button(DESK, if desktop { "Desktop shortcut, on" } else { "Desktop shortcut, off" }, EDGE - 2.0, 256.0, 180.0, 30.0);
        for id in [MAIN, BACK] { button(id, "", 0.0, 0.0, 10.0, 10.0); } button(CLOSE, "Close", W - 42.0, 12.0, 30.0, 30.0); ShowWindow(GetDlgItem(h, CLOSE), 5); SendMessageW(GetDlgItem(h, NAMED), 0xC5, 24, 0); SendMessageW(GetDlgItem(h, KEY), 0xC5, 200, 0); fonts(h, k); name_picks(h);
        SetTimer(h, 1, 15, null_mut()); ShowWindow(h, 5); show(h);
        let mut m: Msg = std::mem::zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { if IsDialogMessageW(h, &mut m) == 0 { TranslateMessage(&m); DispatchMessageW(&m); } }
    }
    with(|u| if u.removing && u.stage == Stage::Done { sweep(&u.exe); }); 0
}
