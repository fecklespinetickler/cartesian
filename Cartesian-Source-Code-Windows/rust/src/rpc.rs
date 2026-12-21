//! Discord's "what I'm doing" line, for the Windows app. Discord's own program listens on a named pipe on this
//! computer, so nothing here touches the internet. A web page is not allowed to do this: Discord keeps that for partners.
use crate::json::J;
use std::fs::{File, OpenOptions};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq)]
struct Line { id: String, details: String, state: String, since: f64 }
static WANT: Mutex<Option<Line>> = Mutex::new(None);
static AWAKE: AtomicBool = AtomicBool::new(false);

/// Messages are a kind, a length, then JSON.
pub fn frame(kind: u32, j: &J) -> Vec<u8> { let t = j.text(); let mut b = kind.to_le_bytes().to_vec(); b.extend((t.len() as u32).to_le_bytes()); b.extend(t.as_bytes()); b }
/// Read until Discord answers. Kind 1 is an answer, 2 says goodbye, 3 asks whether we are still here.
fn answer(p: &mut (impl Read + Write)) -> Result<J> {
    loop {
        let mut h = [0; 8]; p.read_exact(&mut h)?; let (kind, n) = (u32::from_le_bytes([h[0], h[1], h[2], h[3]]), u32::from_le_bytes([h[4], h[5], h[6], h[7]])); if n > 1_000_000 { return Err(Error::new(ErrorKind::InvalidData, "too long")); } let mut b = vec![0; n as usize]; p.read_exact(&mut b)?;
        let j = J::parse(&String::from_utf8_lossy(&b)).unwrap_or(J::Null); match kind { 1 => return Ok(j), 3 => p.write_all(&frame(4, &j))?, _ => return Err(Error::new(ErrorKind::ConnectionAborted, "Discord closed the line")) }
    }
}
pub fn greet(p: &mut (impl Read + Write), id: &str) -> Result<J> { p.write_all(&frame(0, &obj! { "v" => 1.0, "client_id" => id }))?; answer(p) }
/// Set the line, or take it away.
pub fn tell(p: &mut (impl Read + Write), what: Option<(&str, &str, f64)>, n: f64) -> Result<J> {
    let a = what.map_or(J::Null, |(d, s, t)| { let mut a = obj! { "details" => d, "timestamps" => obj! { "start" => t } }; if s.chars().count() > 1 { a.set("state", s); } a });
    p.write_all(&frame(1, &obj! { "cmd" => "SET_ACTIVITY", "nonce" => format!("asymptote-{n}"), "args" => obj! { "pid" => std::process::id() as f64, "activity" => a } }))?; answer(p)
}
fn open(id: &str) -> Option<File> { (0..10).find_map(|i| { let mut f = OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")).ok()?; greet(&mut f, id).ok().filter(|j| j.get("evt").s() == "READY").map(|_| f) }) }
/// Ask for this to be shown. An empty id takes it away. The rest happens on a thread of its own, because Discord may be closed or slow.
pub fn show(id: &str, details: &str, state: &str) {
    let cut = |s: &str| s.chars().filter(|c| !c.is_control()).take(120).collect::<String>(); let mut w = WANT.lock().unwrap_or_else(|e| e.into_inner()); let since = w.as_ref().map_or_else(|| crate::maths::now_ms().floor(), |x| x.since);
    *w = if (15..=22).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()) && details.chars().count() > 1 { Some(Line { id: id.into(), details: cut(details), state: cut(state), since }) } else { None };
    if w.is_some() && !AWAKE.swap(true, SeqCst) { std::thread::spawn(keep_up); }
}
fn keep_up() {
    let mut pipe: Option<(String, File)> = None; let mut shown: Option<Line> = None; let mut at = Instant::now(); let mut n = 0.0;
    loop {
        std::thread::sleep(Duration::from_secs(1)); let want = WANT.lock().unwrap_or_else(|e| e.into_inner()).clone(); if want == shown && (want.is_none() || at.elapsed().as_secs() < 60) { continue; } // said again each minute, in case Discord was restarted
        n += 1.0; let Some(w) = want else { if let Some((_, f)) = &mut pipe { let _ = tell(f, None, n); } pipe = None; shown = None; continue; };
        if pipe.as_ref().map_or(true, |p| p.0 != w.id) { pipe = open(&w.id).map(|f| (w.id.clone(), f)); }
        let done = pipe.as_mut().map_or(false, |(_, f)| tell(f, Some((&w.details, &w.state, w.since)), n).is_ok());
        if done { shown = Some(w); at = Instant::now(); std::thread::sleep(Duration::from_secs(4)); /* Discord allows five changes in twenty seconds */ } else { pipe = None; shown = None; std::thread::sleep(Duration::from_secs(20)); }
    }
}
