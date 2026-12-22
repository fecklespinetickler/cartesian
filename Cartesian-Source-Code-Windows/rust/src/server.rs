//! Loopback-only server between the window and the logic, and the save files. It accepts connections
//! from this computer only, and commands only with the key made at each start.
use crate::api;
use crate::edition::{ICON, ID, NAME, OTHER};
use crate::json::J;
use crate::state::{day_key, today, App};
use crate::store::{self, Save};
use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// How the last attempt to save went.
#[derive(Default)]
struct Last { at: f64, trouble: bool }
pub struct Server { pub app: Mutex<App>, pub token: String, pub port: u16, pub data: PathBuf, /** screens from disk instead of from inside the program */ pub web: Option<PathBuf>, /** where each track is in this program */ ost: Vec<(u64, u64)>, saving: Mutex<()>, last: Mutex<Last>, /** the save folder in use: the guest's is `data` itself, and each account has one inside it */ home: Mutex<PathBuf>, /** a Google sign-in waiting for its answer: the state it must carry, then the code */ oauth: Mutex<(String, String)> }
/// The screens, built into the program: each style sheet and script in ui/css and ui/js by its name.
macro_rules! files { (css $($c:literal)* ; js $($j:literal)*) => { &[$((concat!("/css/", $c, ".css"), "text/css", include_bytes!(concat!("../ui/css/", $c, ".css")) as &[u8]),)* $((concat!("/js/", $j, ".js"), "text/javascript", include_bytes!(concat!("../ui/js/", $j, ".js")) as &[u8]),)* ("/", "text/html", include_bytes!("../ui/index.html")), ("/math.ttf", "font/ttf", include_bytes!("../ui/math.ttf")), ("/icon.svg", "image/svg+xml", ICON.as_bytes())] } }
pub const FILES: &[(&str, &str, &[u8])] = files!(css "font" "themes" "base" "frame" "questions" "rewards" "calculator" "notepad" "motion" "map" "profile" "friends" "learn" "arcade" "night" "finale" "small" ; js "edition" "sound" "music" "night" "scene" "motion" "names" "symbols" "board" "graph" "notes" "shapes" "me" "accounts" "cloud" "core" "panels" "calc" "cursor" "questions" "start" "learn" "course" "practice" "arcade" "games" "mocks" "papers" "progress" "settings" "profile" "log" "friends" "leaders" "open");
/// The only things kept in secrets.dat, which Windows locks to this user: who is signed in, and the Gemini key.
const SECRETS: [&str; 2] = ["session", "gemini"];
const BACK: &str = "<!DOCTYPE html><meta charset=\"utf-8\"><title>NAME</title><body style=\"font:20px/1.6 system-ui;display:grid;place-items:center;height:90vh;margin:0;background:#111723;color:#eef2fa\"><p>You can close this tab and go back to NAME.</p>";

// ---------------------------------------------------------------- the save files
// save.json is the newest, save.json.bak the one before it, and backups\ has one for each of the last
// 14 days used, plus one made before anything is erased or replaced. progress.json is the save of
// versions 1 and 2. It is read once and never changed, so an older copy of the app still works.
fn open(p: &Path) -> Option<Result<Save, String>> { fs::read(p).ok().map(|b| store::unpack(&String::from_utf8_lossy(&b))) }
fn backups(dir: &Path) -> Vec<(PathBuf, Save)> { let mut v: Vec<(PathBuf, Save)> = fs::read_dir(dir.join("backups")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().map_or(false, |x| x == "json")).filter_map(|p| open(&p).and_then(|x| x.ok()).map(|x| (p, x))).collect(); v.sort_by(|a, b| b.1.at.total_cmp(&a.1.at)); v }
/// The newest save that is whole, and something to tell the student if it was not the last one written.
pub fn load(dir: &Path) -> (Save, String) {
    let mut best: Option<Save> = None; let mut hurt = false; let main = dir.join("save.json");
    for (i, p) in [main.clone(), dir.join("save.json.tmp"), dir.join("save.json.bak")].iter().enumerate() { match open(p) { Some(Ok(x)) => if best.as_ref().map_or(true, |b| x.rev > b.rev) { best = Some(x); }, Some(Err(_)) if i != 1 => { hurt = true; let _ = fs::copy(p, dir.join("save-unreadable.json")); } _ => {} } }
    if best.is_none() { best = backups(dir).into_iter().next().map(|x| x.1); if best.is_some() { hurt = true; } }
    if let Some(b) = best { return (b, if hurt { "Your last save was damaged, so the app went back to the newest good copy.".into() } else { String::new() }); }
    for p in [dir.join("progress.json"), dir.join("progress.json.bak")] { match open(&p) { Some(Ok(x)) => { if x.s.get("v").n() < 2.0 { let _ = fs::copy(&p, dir.join("progress-version1.json")); } return (x, String::new()); } Some(Err(_)) => { hurt = true; let _ = fs::copy(&p, dir.join("progress-unreadable.json")); } None => {} } }
    (Save { s: J::Obj(vec![]), rev: 0.0, at: 0.0 }, if hurt { "Your save could not be read. A copy of it is in the save folder: see Settings.".into() } else { String::new() })
}
/// Open a save folder. A save from before Gauss is put with the backups and a fresh one is started.
fn enter(dir: &Path) -> std::io::Result<(App, f64)> {
    fs::create_dir_all(dir.join("backups"))?; let (x, mut note) = load(dir); let mut kind = "bad"; let (mut s, mut rev) = (x.s, x.rev);
    if let Some(new) = store::begin(&s) { write(&dir.join("backups").join("before-gauss.json"), &store::pack(&s, rev, if x.at > 0.0 { x.at } else { crate::maths::now_ms() }))?; s = new; rev += 1.0; note = store::BEGUN.into(); kind = ""; }
    let mut app = App::new(s); app.rev = rev; if !note.is_empty() { app.toast(note, kind); app.dirty = true; } Ok((app, x.at))
}
fn secrets(data: &Path) -> J { fs::read(data.join("secrets.dat")).ok().and_then(|b| crate::win::seal(&b, false)).and_then(|b| J::parse(&String::from_utf8_lossy(&b)).ok()).filter(|j| matches!(j, J::Obj(_))).unwrap_or(J::Obj(vec![])) }
/// Put one secret away, or take it out with null.
fn keep_secret(data: &Path, k: &str, v: &J) -> bool { let mut j = secrets(data); if v.is_null() { j.remove(k); } else { j.set(k, v.clone()); } let tmp = data.join("secrets.tmp"); crate::win::seal(j.text().as_bytes(), true).map_or(false, |b| fs::write(&tmp, b).and_then(|_| fs::rename(&tmp, data.join("secrets.dat"))).is_ok()) }
/// What setup asks about. `account` is true when someone is signed in, and their Gemini key is kept online.
#[derive(Clone, PartialEq, Debug)] pub struct Choices { pub name: String, pub course: String, pub look: String, pub music: bool, pub account: bool }
/// Is this shaped like a Gemini key?
pub fn good_key(k: &str) -> bool { (20..=200).contains(&k.len()) && k.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)) }
fn home(data: &Path) -> (PathBuf, bool) { let j = secrets(data); let uid = j.get("session").get("uid").s().to_string(); (account(data, &uid).unwrap_or(data.into()), !uid.is_empty()) }
/// What is chosen at the moment: the save's own settings, or the usual ones when there is no save.
pub fn chosen(data: &Path) -> Choices { let (home, account) = home(data); let a = App::new(load(&home).0.s); let s = |k: &str| a.s.get(k).s().to_string(); Choices { name: s("name"), course: s("course"), look: s("look"), music: a.s.get("music").b(), account } }
/// Put what was picked in setup into the save. The app must be closed. A save that needs mending is left for the app.
pub fn choose(data: &Path, want: &Choices, key: &str) -> std::io::Result<()> {
    if good_key(key) { fs::create_dir_all(data)?; if !keep_secret(data, "gemini", &key.into()) { return Err(std::io::Error::new(std::io::ErrorKind::Other, "the key could not be locked away")); } }
    if chosen(data) == *want { return Ok(()); } let home = home(data).0; fs::create_dir_all(home.join("backups"))?; let (x, note) = load(&home); if !note.is_empty() || store::begin(&x.s).is_some() { return Ok(()); }
    let mut a = App::new(x.s); a.s.set("name", want.name.chars().filter(|c| !c.is_control()).take(24).collect::<String>().trim()); if ["AS", "A2"].contains(&want.course.as_str()) { a.s.set("course", want.course.as_str()); } if ["system", "light", "dark"].contains(&want.look.as_str()) { a.s.set("look", want.look.as_str()); } a.s.set("music", want.music);
    write(&home.join("save.json"), &store::pack(&a.s, x.rev + 1.0, crate::maths::now_ms()))
}
fn account(data: &Path, uid: &str) -> Option<PathBuf> { if uid.is_empty() { Some(data.into()) } else if uid.len() <= 128 && uid.bytes().all(|b| b.is_ascii_alphanumeric()) { Some(data.join("accounts").join(uid)) } else { None } }
/// Write a file so that it is either complete or not there at all, and check it by reading it back.
fn write(p: &Path, text: &str) -> std::io::Result<()> {
    let tmp = p.with_extension("json.tmp"); let mut h = fs::File::create(&tmp)?; h.write_all(text.as_bytes())?; h.sync_all()?; drop(h);
    if fs::read(&tmp)? != text.as_bytes() { return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "the file did not read back the same")); } if p.ends_with("save.json") && p.exists() { fs::rename(p, p.with_extension("json.bak"))?; } fs::rename(&tmp, p)
}
/// build.ps1 puts the music at the end of the program: the tracks, their lengths, how many, and a marker.
fn soundtrack() -> std::io::Result<Vec<(u64, u64)>> {
    let mut f = fs::File::open(std::env::current_exe()?)?; let all = f.seek(SeekFrom::End(0))?; let mut end = [0; 12]; f.seek(SeekFrom::End(-12))?; f.read_exact(&mut end)?; if &end[4..] != b"ASYMUSIC" { return Ok(vec![]); }
    let n = u32::from_le_bytes([end[0], end[1], end[2], end[3]]) as u64; if n > 10_000 { return Ok(vec![]); } let mut b = vec![0; n as usize * 8]; f.seek(SeekFrom::End(-12 - n as i64 * 8))?; f.read_exact(&mut b)?;
    let sizes: Vec<u64> = b.chunks(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect(); let Some(mut at) = all.checked_sub(12 + n * 8 + sizes.iter().sum::<u64>()) else { return Ok(vec![]) }; Ok(sizes.into_iter().map(|s| { at += s; (at - s, s) }).collect())
}
fn track(at: (u64, u64)) -> std::io::Result<Vec<u8>> { let mut f = fs::File::open(std::env::current_exe()?)?; f.seek(SeekFrom::Start(at.0))?; let mut b = vec![0; at.1 as usize]; f.read_exact(&mut b)?; Ok(b) }
impl Server {
    pub fn start(port: u16, token: String, data: PathBuf, web: Option<PathBuf>) -> std::io::Result<Arc<Server>> {
        fs::create_dir_all(&data)?; let l = TcpListener::bind(("127.0.0.1", port))?; let home = account(&data, secrets(&data).get("session").get("uid").s()).unwrap_or(data.clone()); let (app, at) = enter(&home)?;
        let s = Arc::new(Server { app: Mutex::new(app), token, port: l.local_addr()?.port(), data, web, ost: soundtrack().unwrap_or_default(), saving: Mutex::new(()), last: Mutex::new(Last { at, trouble: false }), home: Mutex::new(home), oauth: Mutex::new(Default::default()) });
        let a = s.clone(); std::thread::spawn(move || for c in l.incoming().flatten() { let s = a.clone(); std::thread::spawn(move || { let _ = s.serve(c); }); });
        let a = s.clone(); std::thread::spawn(move || loop { std::thread::sleep(Duration::from_millis(400)); a.save(); }); Ok(s)
    }
    pub fn url(&self) -> String { format!("http://127.0.0.1:{}/?t={}", self.port, self.token) }
    /// The chosen look and window material.
    pub fn settings(&self) -> (String, String) { let a = self.lock(); (a.s.get("look").s().into(), a.s.get("material").s().into()) }
    fn dir(&self) -> PathBuf { self.home.lock().unwrap_or_else(|e| e.into_inner()).clone() }
    fn lock(&self) -> MutexGuard<'_, App> { self.app.lock().unwrap_or_else(|e| e.into_inner()) }
    /// Write changes to disk (after every command, and tried again twice a second if that failed), and refresh today's backup every 2 minutes.
    pub fn save(&self) {
        let _one = self.saving.lock(); let text = { let mut a = self.lock(); if !a.dirty { return; } a.dirty = false; a.packed() }; let home = self.dir(); let r = write(&home.join("save.json"), &text);
        let mut t = self.last.lock().unwrap_or_else(|e| e.into_inner());
        match r {
            Ok(_) => { *t = Last { at: crate::maths::now_ms(), trouble: false }; let b = home.join("backups").join(format!("{}.json", day_key(today()))); if fs::metadata(&b).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).map_or(true, |e| e.as_secs() > 120) { let _ = write(&b, &text); self.prune(); } }
            Err(_) => { let mut a = self.lock(); a.dirty = true; if !t.trouble { a.toast("Your progress could not be saved. Keep the app open: it will keep trying.", "bad"); } t.trouble = true; }
        }
    }
    /// Keep 14 daily backups and the last 6 made before something was replaced.
    fn prune(&self) { for (pre, keep) in [(false, 14), (true, 6)] { for (p, _) in backups(&self.dir()).into_iter().filter(|b| b.0.file_name().map_or(false, |n| n.to_string_lossy().starts_with("before")) == pre).skip(keep) { let _ = fs::remove_file(p); } } }
    fn keep_copy(&self) { let (text, rev) = { let a = self.lock(); (a.packed(), a.rev) }; let _ = write(&self.dir().join("backups").join(format!("before-{rev}.json")), &text); self.prune(); }

    fn serve(&self, c: TcpStream) -> std::io::Result<()> {
        c.set_read_timeout(Some(Duration::from_secs(120)))?; c.set_nodelay(true)?; let mut out = c.try_clone()?; let mut r = BufReader::new(c); let host = format!("127.0.0.1:{}", self.port);
        loop {
            let mut head = vec![]; let mut size = 0; loop { let mut l = String::new(); let n = r.by_ref().take(16384).read_line(&mut l)?; size += n; if n == 0 || size > 65536 { return Ok(()); } let l = l.trim_end(); if l.is_empty() { break; } head.push(l.to_string()); }
            let h = |k: &str| head.iter().skip(1).find_map(|l| l.split_once(':').filter(|x| x.0.eq_ignore_ascii_case(k)).map(|x| x.1.trim().to_string())).unwrap_or_default(); let mut f = head.first().map_or("", |x| x).split(' '); let (method, target) = (f.next().unwrap_or(""), f.next().unwrap_or("")); let (path, query) = target.split_once('?').unwrap_or((target, ""));
            let n: u64 = h("content-length").parse().unwrap_or(0); if n > 32_000_000 { return self.reply(&mut out, 413, "text/plain", b"too large"); } let mut body = vec![]; r.by_ref().take(n).read_to_end(&mut body)?;
            if h("host") != host { self.reply(&mut out, 403, "text/plain", b"forbidden")?; }
            else if let Some(name) = path.strip_prefix("/api/") {
                if method != "POST" || h("x-token") != self.token { self.reply(&mut out, 403, "text/plain", b"forbidden")?; }
                else { let j = self.call(name, &String::from_utf8_lossy(&body)); self.reply(&mut out, 200, "application/json", j.text().as_bytes())?; }
            } else if let Some(i) = path.strip_prefix("/ost/") { // the soundtrack, from the end of this program
                let x = if query == format!("t={}", self.token) && method == "GET" { i.parse::<usize>().ok().and_then(|i| self.ost.get(i)).and_then(|x| track(*x).ok()) } else { None }; match x { Some(b) => self.reply(&mut out, 200, "audio/webm", &b)?, None => self.reply(&mut out, 404, "text/plain", b"not found")? }
            } else if path == "/signin" { // the browser coming back from Google. It must carry the state that this app made
                let q = |k: &str| query.split('&').find_map(|p| p.split_once('=').filter(|p| p.0 == k)).map_or("", |p| p.1).to_string(); let mut w = self.oauth.lock().unwrap_or_else(|e| e.into_inner());
                if method == "GET" && !w.0.is_empty() && w.1.is_empty() && q("state") == w.0 { let c = q("code"); w.1 = if c.is_empty() { "no".into() } else { c }; drop(w); self.reply(&mut out, 200, "text/html", BACK.replace("NAME", NAME).as_bytes())?; } else { drop(w); self.reply(&mut out, 404, "text/plain", b"not found")?; }
            } else {
                let file = self.web.as_ref().filter(|_| path != "/icon.svg").and_then(|w| { let p = if path == "/" { "index.html" } else { &path[1..] }; if p.contains("..") || p.contains(':') || p.contains('\\') || p.starts_with('/') { None } else { fs::read(w.join(p)).ok() } });
                match FILES.iter().find(|x| x.0 == path) { Some(x) if method == "GET" => { let b = file.as_deref().unwrap_or(x.2); if path == "/" { self.reply(&mut out, 200, x.1, String::from_utf8_lossy(b).replace("Asymptote", NAME).replace("data-ed=\"asymptote\"", &format!("data-ed=\"{ID}\"")).as_bytes())? } else { self.reply(&mut out, 200, x.1, b)? } } _ => self.reply(&mut out, 404, "text/plain", b"not found")? }
            }
        }
    }
    /// Commands about files on this computer. The rest are in api.rs.
    fn local(&self, name: &str, a: &J) -> Option<J> {
        let wrap = |d: J| Some(obj! { "d" => d });
        match name {
            "saved" => { let l = self.last.lock().unwrap_or_else(|e| e.into_inner()); let (at, bad) = (l.at, l.trouble); drop(l); wrap(obj! { "at" => at, "ok" => !bad, "busy" => self.lock().dirty }) }
            "backups" => wrap(J::Arr(backups(&self.dir()).into_iter().map(|(p, x)| { let mut o = store::brief(&x); let id = p.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()); o.set("before", id.starts_with("before")); o.set("id", id); o }).collect())),
            "restore" => { let id = a.get("id").s(); match backups(&self.dir()).into_iter().find(|b| b.0.file_name().map_or(false, |n| n.to_string_lossy() == id)) { Some(b) => { self.keep_copy(); let mut app = self.lock(); app.replace(b.1); Some(api::reply(&mut app, "boot", &J::Null)) } None => Some(obj! { "error" => "That backup is no longer there." }) } }
            "folder" => { crate::win::open(&self.dir().to_string_lossy()); wrap(J::Bool(true)) }
            // what must not sit in a plain file: the sign-in and the Gemini key
            "secret" => {
                let k = a.get("k").s(); if k == "other" { return wrap(secrets(&self.data.with_file_name(OTHER)).get("session").clone()); } if !SECRETS.contains(&k) { return Some(obj! { "error" => "Unknown secret" }); } if !a.members().iter().any(|m| m.0 == "v") { return wrap(secrets(&self.data).get(k).clone()); }
                if keep_secret(&self.data, k, a.get("v")) { wrap(J::Bool(true)) } else { Some(obj! { "error" => "That could not be stored safely on this computer." }) }
            }
            // what Discord shows. An empty id shows nothing
            "discord" => { crate::rpc::show(a); wrap(J::Bool(true)) }
            // change to an account's save folder, or with no account back to the guest's
            "profile" => {
                let Some(dir) = account(&self.data, a.get("uid").s()) else { return Some(obj! { "error" => "That account has an unexpected name." }) }; self.save(); let _one = self.saving.lock();
                match enter(&dir) { Ok((app, at)) => { let mut now = self.lock(); if now.dirty { return Some(obj! { "error" => "Your progress has not been saved yet, so the account was not changed. Try again in a moment." }); } *now = app; *self.home.lock().unwrap_or_else(|e| e.into_inner()) = dir; *self.last.lock().unwrap_or_else(|e| e.into_inner()) = Last { at, trouble: false }; Some(api::reply(&mut now, "boot", &J::Null)) } Err(_) => Some(obj! { "error" => "That account’s folder could not be opened." }) }
            }
            // sign in with Google in the student's own browser
            "oauthOpen" => { let (u, s) = (a.get("url").s(), a.get("state").s()); if !u.starts_with("https://accounts.google.com/") || s.len() < 20 { return Some(obj! { "error" => "That sign-in address is not Google’s." }); } *self.oauth.lock().unwrap_or_else(|e| e.into_inner()) = (s.into(), String::new()); crate::win::open(u); wrap(J::Bool(true)) }
            // the site where the past papers are kept, in the student's own browser
            "pearson" => { let u = a.get("url").s(); if !u.starts_with("https://qualifications.pearson.com/") { return Some(obj! { "error" => "That is not a Pearson page." }); } crate::win::open(u); wrap(J::Bool(true)) }
            "oauthCode" => { let mut w = self.oauth.lock().unwrap_or_else(|e| e.into_inner()); if a.get("stop").b() { *w = Default::default(); return wrap(J::Null); } if w.1.is_empty() { return wrap(J::Null); } let c = std::mem::take(&mut *w).1; wrap(c.into()) }
            "ost" => wrap(J::Arr((0..self.ost.len()).map(|i| obj! { "src" => format!("/ost/{i}?t={}", self.token) }).collect())),

            _ => None,
        }
    }
    /// Run a command. A fault in one question must not take the app down.
    pub fn call(&self, name: &str, body: &str) -> J {
        let a = if body.is_empty() { J::Null } else { match J::parse(body) { Ok(a) => a, Err(e) => return obj! { "error" => e } } };
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if let Some(d) = api::pure(name, &a) { return obj! { "d" => d }; } if let Some(r) = self.local(name, &a) { return r; } if name == "reset" || name == "import" { self.keep_copy(); }
            api::reply(&mut self.lock(), name, &a)
        }));
        self.save(); // on disk before the screen hears back, so a crash or power cut straight after loses nothing
        r.unwrap_or_else(|_| obj! { "error" => "Something went wrong with that. Try again, or go back and choose another question." })
    }
    fn reply(&self, o: &mut TcpStream, code: u16, kind: &str, body: &[u8]) -> std::io::Result<()> {
        let word = match code { 200 => "OK", 403 => "Forbidden", 404 => "Not Found", _ => "Error" };
        let mut b = format!("HTTP/1.1 {code} {word}\r\nContent-Type: {kind}{}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nContent-Security-Policy: default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; media-src 'self' blob:; frame-src blob:; connect-src 'self' https://identitytoolkit.googleapis.com https://securetoken.googleapis.com https://firestore.googleapis.com https://oauth2.googleapis.com https://generativelanguage.googleapis.com; frame-ancestors 'none'; form-action 'none'; base-uri 'none'\r\n\r\n", if kind.starts_with("audio") || kind.starts_with("font") { "" } else { "; charset=utf-8" }, body.len()).into_bytes(); b.extend_from_slice(body); o.write_all(&b)
    }
}
