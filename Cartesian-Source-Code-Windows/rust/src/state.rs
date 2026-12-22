//! The student's record: mastery, stars, XP, streaks, rewards, and moving old saves forward.
use crate::bank::{self, Mark, Q, T};
use crate::course::*;
use crate::json::J;
use crate::maths::{now_ms, rnd};
use crate::quiz::Quiz;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Marks and shape of a question type. Constant for a type, so one example is enough.
pub struct Info { pub m: f64, pub am: f64, pub n: usize, pub auto: bool }
pub fn info(id: &str) -> &'static Info {
    static I: OnceLock<HashMap<&'static str, Info>> = OnceLock::new();
    &I.get_or_init(|| bank::all().map(|t| { let q = bank::make(t, 1); (t.0, Info { m: q.marks(), am: auto_marks(&q), n: q.parts.len(), auto: q.parts.iter().all(|p| !p.written()) }) }).collect())[id]
}
impl bank::Part { pub fn written(&self) -> bool { self.a.kind == bank::Kind::Written } }
/// Marks the app can award itself, leaving out written reasoning.
pub fn auto_marks(q: &Q) -> f64 { q.parts.iter().filter(|p| !p.written()).map(|p| p.m).sum() }

// ---------------------------------------------------------------- dates, on the computer's own clock
#[cfg(not(target_arch = "wasm32"))]
extern "system" { fn GetLocalTime(t: *mut [u16; 8]); }
fn days_from(y: i64, m: i64, d: i64) -> i64 { let y = if m <= 2 { y - 1 } else { y }; let era = y.div_euclid(400); let yoe = y - era * 400; let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1; era * 146097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719468 }
fn civil(z: i64) -> (i64, i64, i64) { let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097; let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); let mp = (5 * doy + 2) / 153; let m = if mp < 10 { mp + 3 } else { mp - 9 }; (yoe + era * 400 + (m <= 2) as i64, m, doy - (153 * mp + 2) / 5 + 1) }
#[cfg(target_arch = "wasm32")]
pub fn today() -> i64 { crate::maths::page_day() }
#[cfg(not(target_arch = "wasm32"))]
pub fn today() -> i64 { let mut t = [0u16; 8]; unsafe { GetLocalTime(&mut t) }; days_from(t[0] as i64, t[1] as i64, t[3] as i64) }
pub fn day_key(d: i64) -> String { let (y, m, d) = civil(d); format!("{y}-{m:02}-{d:02}") }

// ---------------------------------------------------------------- the app's memory
pub struct App { pub s: J, pub quiz: Option<Quiz>, /** chapter challenge in progress or just finished */ pub chal: J, pub toasts: Vec<J>, pub dirty: bool, /** goes up with every change, so two copies of a save can be told apart */ pub rev: f64 }

/// The kind of save this version writes. Gauss is 4, and starts everyone afresh: see store::begin.
pub const VERSION: f64 = 4.0;
/// What is kept when everything else is erased: how the app looks and sounds.
pub const PREFS: [&str; 22] = ["night", "crick", "cvol", "rain", "rvol", "clack", "ndeg", "look", "material", "sound", "vol", "bgk", "move", "music", "mvol", "board", "ai", "course", "mods", "cursor", "panels", "discord"];
pub fn fresh() -> J { obj! { "v" => VERSION, "name" => "", "course" => "A2", "look" => "system", "material" => "acrylic", "bg" => "curves", "bgk" => 60.0, "bgf" => "2sin(x + t) + cos(2x - t)", "move" => "full", "music" => true, "mvol" => 50.0, "ai" => true, "discord" => true, "soc" => J::Obj(vec![]), "full" => J::Obj(vec![]), "board" => true, "stat" => J::Obj(vec![]), "ach" => J::Obj(vec![]), "day" => J::Obj(vec![]), "theme" => THEMES[0].0, "mods" => J::Arr(options().iter().filter(|b| b.id.ends_with('1')).take(2).map(|b| J::from(b.id)).collect()), "title" => "", "extra" => false, "sound" => true, "vol" => 70.0, "crick" => true, "cvol" => 45.0, "rain" => true, "rvol" => 45.0, "clack" => true, "xp" => 0.0, "days" => J::Obj(vec![]), "ch" => J::Obj(vec![]), "types" => J::Obj(vec![]), "base" => J::Null, "errs" => J::Arr(vec![]), "tags" => J::Obj(vec![]), "exams" => J::Arr(vec![]), "best" => J::Obj(vec![]) } }

/// Bring a save from the first version (35 units) to the textbook's chapters.
pub fn migrate(mut s: J) -> J {
    for (k, v) in fresh().members() { if s.get(k).is_null() && !v.is_null() { s.set(k, v.clone()); } }
    if s.get("v").n() < 2.0 {
        let old = s.get("units").clone();
        for c in CHAPTERS {
            let us: Vec<&J> = c.old.iter().map(|u| old.get(u)).filter(|u| !u.is_null()).collect(); if us.is_empty() { continue; }
            let ms: Vec<f64> = us.iter().filter_map(|u| u.get("m").num()).collect(); let stars = if us.len() < c.old.len() { 0.0 } else { us.iter().map(|u| u.get("stars").n()).fold(3.0, f64::min) };
            let mut r = obj! { "m" => if ms.is_empty() { None } else { Some(ms.iter().sum::<f64>() / ms.len() as f64) }, "stars" => stars, "n" => us.iter().map(|u| u.get("n").n()).sum::<f64>() };
            if us.len() == c.old.len() && us.iter().all(|u| u.get("placed").b() || u.get("stars").n() > 0.0) { r.set("placed", true); }
            s.entry("ch").set(c.id, r);
        }
        for q in s.entry("base").entry_opt("qs").map(|q| q.arr_mut().iter_mut()).into_iter().flatten() { let c = chapter_of(q.get("tpl").s()).id; q.set("u", c); }
        for x in s.entry("exams").arr_mut() { if x.get("state").s() == "done" { let u = crate::exam::by_chapter_marks(x); x.set("units", u); } }
        s.remove("units"); s.set("v", 2.0);
    }
    if s.get("v").n() < 3.0 { // fully correct baseline answers now count as full mastery, unless that chapter has been worked on since
        let sure: Vec<String> = s.get("base").get("qs").arr().iter().filter(|q| s.get("base").get("done").b() && q.get("pc").n() >= 0.999).map(|q| q.get("u").s().to_string()).collect();
        for u in sure { if chapter(&u).is_none() { continue; } let r = s.entry("ch").entry(&u); if r.get("n").n() == 0.0 { r.set("m", 1.0); r.set("placed", true); } }
        let ex: Vec<J> = s.get("exams").arr().iter().filter(|x| x.get("state").s() == "done").cloned().collect(); let t = s.entry("stat"); for x in &ex { for k in crate::exam::feats(x) { let n = t.get(k).n(); t.set(k, n + 1.0); } } s.set("v", 3.0);
    }
    if s.get("v").n() < 4.0 { s.remove("track"); s.set("v", 4.0); } // the soundtrack is now the only music
    s.entry("exams").arr_mut().retain(|x| x.get("qs").arr().iter().all(|q| bank::find(q.get("tpl").s()).is_some()));
    s.entry("errs").arr_mut().retain(|e| bank::find(e.get("tpl").s()).is_some());
    if !THEMES.iter().any(|t| t.0 == s.get("theme").s()) && !crate::game::MORE_THEMES.iter().any(|t| t.0 == s.get("theme").s()) { s.set("theme", THEMES[0].0); }
    s
}
impl J { /** A member that exists, without creating it. */ pub fn entry_opt(&mut self, k: &str) -> Option<&mut J> { if self.get(k).is_null() { None } else { Some(self.entry(k)) } } }

pub fn words(x: &J) -> Vec<String> { x.arr().iter().map(|v| v.s().to_string()).collect() }
/// Stars for a share of 1: one from 40%, two from 70% and three from 90%.
pub fn star_of(m: f64) -> f64 { if m >= 0.9 { 3.0 } else if m >= 0.7 { 2.0 } else if m >= 0.4 { 1.0 } else { 0.0 } }
pub fn xp_level(xp: f64) -> f64 { ((-1.0 + (1.0 + 8.0 * xp / 150.0).sqrt()) / 2.0).floor() + 1.0 }
pub fn level_at(l: f64) -> f64 { 150.0 * (l - 1.0) * l / 2.0 }

impl App {
    pub fn new(saved: J) -> App {
        let old = saved.get("v").num().map_or(false, |v| v < 3.0); let first = saved.get("full").is_null(); let mut a = App { s: migrate(saved), quiz: None, chal: J::Null, toasts: vec![], dirty: false, rev: 0.0 };
        a.crown(); if first { a.finish_levels(true); a.dirty = false; } if old || a.s.get("fin").is_null() { a.s.set("fin", 1.0); let n = a.prizes(true); a.dirty = true; if n > 0 { a.toasts.push(obj! { "kind" => "ach", "msg" => format!("{} already earned", plural(n as f64, "achievement")), "sub" => "For what you had done before this version" }); } } a
    }
    /// Swap in another save, such as a backup. It becomes the newest one.
    pub fn replace(&mut self, x: crate::store::Save) { let (rev, t) = (self.rev.max(x.rev), std::mem::take(&mut self.toasts)); *self = App::new(x.s); self.rev = rev; self.toasts.extend(t); self.dirty = true; }
    pub fn packed(&self) -> String { crate::store::pack(&self.s, self.rev, now_ms()) }
    pub fn toast(&mut self, msg: impl Into<String>, kind: &str) { let m: String = msg.into(); self.toasts.push(obj! { "msg" => m, "kind" => kind }); }
    pub fn save(&mut self) { self.dirty = true; }
    pub fn course(&self) -> &str { self.s.get("course").s() }
    /// The option modules being studied, in the order of the course.
    pub fn mods(&self) -> Vec<String> { words(self.s.get("mods")) }
    pub fn scope(&self) -> Vec<&'static Ch> { let a2 = self.course() == "A2"; let m = self.mods(); CHAPTERS.iter().filter(|c| (a2 || c.yr() == "AS") && taken(c, &m)).collect() }
    pub fn rec(&self, id: &str) -> &J { self.s.get("ch").get(id) }
    pub fn rec_mut(&mut self, id: &str) -> &mut J { self.s.entry("ch").entry(id) }
    pub fn mastery(&self, id: &str) -> Option<f64> { self.rec(id).get("m").num() }
    pub fn stars(&self, id: &str) -> f64 { self.rec(id).get("stars").n() }
    pub fn placed(&self, id: &str) -> bool { self.rec(id).get("placed").b() }
    /// Mastery as stars, 0 to 3: the best of the chapter's challenge and how practice has gone.
    pub fn shine(&self, id: &str) -> f64 { let r = self.rec(id); let n = if self.placed(id) { 9.0 } else { r.get("n").n().max(1.0) }; r.get("m").num().map_or(0.0, |m| star_of(m).min(if n >= 5.0 { 3.0 } else if n >= 3.0 { 2.0 } else { 1.0 })).max(self.stars(id)) }
    pub fn passed(&self, id: &str) -> bool { self.stars(id) > 0.0 || self.placed(id) }
    pub fn status(&self, c: &Ch) -> &'static str { if self.stars(c.id) > 0.0 { "done" } else if self.placed(c.id) { "placed" } else if c.pre.iter().all(|p| self.passed(p)) { "open" } else { "locked" } }
    pub fn owned(&self, kind: &str) -> Vec<&'static str> { CHAPTERS.iter().filter(|c| c.reward.0 == kind && self.stars(c.id) > 0.0).map(|c| c.reward.1).collect() }
    /// Mean mastery of the question types in a section that have been tried, and how many have.
    pub fn section_mastery(&self, s: &Sec) -> (Option<f64>, usize) { let v: Vec<f64> = s.1.iter().filter_map(|t| self.s.get("types").get(t).num()).collect(); if v.is_empty() { (None, 0) } else { (Some(v.iter().sum::<f64>() / s.1.len() as f64), v.len()) } }
    pub fn streak(&self) -> f64 { let has = |d: i64| self.s.get("days").get(&day_key(d)).n() > 0.0; let mut d = today(); if !has(d) { d -= 1; } let mut n = 0.0; while has(d) { n += 1.0; d -= 1; } n }
    pub fn add_xp(&mut self, n: f64) {
        if n <= 0.0 { return; } let xp = self.s.get("xp").n(); let k = day_key(today()); self.s.set("xp", xp + n); let d = self.s.entry("days"); let t = d.get(&k).n(); d.set(&k, t + n); self.count("xp", n);
        if xp_level(xp + n) > xp_level(xp) { let l = xp_level(xp + n); let up = crate::game::RANKS.iter().find(|r| r.0 > xp_level(xp) && r.0 <= l); self.toasts.push(obj! { "kind" => "level", "msg" => format!("Level {l}"), "sub" => up.map_or(String::new(), |r| format!("You are now {} ({})", r.2, r.1)) }); } self.save();
    }
    pub fn next_chapter(&self) -> &'static Ch {
        let sc = self.scope(); let m = |c: &&&'static Ch| (self.mastery(c.id).unwrap_or(0.0) * 1e6) as i64;
        if let Some(c) = sc.iter().find(|c| self.status(c) == "open") { return c; }
        sc.iter().filter(|c| self.status(c) == "placed").min_by_key(m).or_else(|| sc.iter().min_by_key(m)).unwrap()
    }
    /// Fold the result of one question into the record. `total` is the marks it was out of.
    pub fn record(&mut self, ch: &str, tpl: &str, q: &Q, total: f64, res: &[Mark], aw: &[f64], weight: f64) {
        if total <= 0.0 { return; } let s = aw.iter().sum::<f64>() / total; let now = now_ms();
        let r = self.rec_mut(ch); let m = match r.get("m").num() { None => s * 0.75, Some(m) => m + (s - m) * f64::min(0.6, weight * (0.6 + total / 10.0)) }; let n = r.get("n").n(); r.set("m", m); r.set("n", n + 1.0); r.set("at", now);
        let t = self.s.entry("types"); let v = match t.get(tpl).num() { None => s * 0.75, Some(v) => v + (s - v) * 0.5 }; t.set(tpl, v);
        for (i, x) in res.iter().enumerate() { if aw[i] < q.parts[i].m && !x.tag.is_empty() && x.tag != "self" { self.add_tag(&x.tag); } }
        if aw.iter().sum::<f64>() > 0.0 { if let Some(c) = chapter(ch) { self.count(c.s, 1.0); } } if s >= 0.999 { self.count("full", 1.0); }
        if s >= 0.999 { self.s.entry("errs").arr_mut().retain(|e| e.get("tpl").s() != tpl); } else { self.add_err(tpl); }
        self.save();
    }
    pub fn add_tag(&mut self, tag: &str) { let t = self.s.entry("tags"); let n = t.get(tag).n(); t.set(tag, n + 1.0); }
    pub fn add_err(&mut self, tpl: &str) { let e = self.s.entry("errs").arr_mut(); if !e.iter().any(|x| x.get("tpl").s() == tpl) { e.push(obj! { "tpl" => tpl, "at" => now_ms() }); if e.len() > 60 { e.remove(0); } } }
    /// What every screen shows around its content.
    pub fn shell(&self) -> J {
        let xp = self.s.get("xp").n(); let l = xp_level(xp); let (lo, hi) = (level_at(l), level_at(l + 1.0)); let live = self.s.get("exams").arr().iter().find(|x| ["live", "marking"].contains(&x.get("state").s()));
        obj! { "course" => self.s.get("course").clone(), "look" => self.s.get("look").clone(), "material" => self.s.get("material").clone(), "theme" => self.s.get("theme").clone(), "title" => self.s.get("title").clone(), "extra" => self.s.get("extra").b(), "sound" => matches!(self.s.get("sound"), J::Null) || self.s.get("sound").b(), "vol" => self.s.get("vol").num().unwrap_or(60.0), "night" => if self.s.get("night").s().is_empty() { "off" } else { self.s.get("night").s() }, "crick" => self.s.get("crick").b(), "cvol" => self.s.get("cvol").n(), "rain" => self.s.get("rain").b(), "rvol" => self.s.get("rvol").n(), "clack" => self.s.get("clack").b(), "ndeg" => self.s.get("ndeg").clone(), "bg" => self.s.get("bg").clone(), "bgk" => self.s.get("bgk").n(), "bgf" => self.s.get("bgf").clone(), "move" => self.s.get("move").clone(), "music" => self.s.get("music").b(), "mvol" => self.s.get("mvol").n(), "ai" => self.s.get("ai").b(), "name" => self.s.get("name").clone(), "pfp" => self.s.get("pfp").clone(), "skipped" => self.s.get("base").get("skipped").b(), "board" => self.s.get("board").b(), "discord" => self.s.get("discord").b(), "cursor" => self.s.get("cursor").clone(), "panels" => self.s.get("panels").clone(), "mods" => self.s.get("mods").clone(), "soc" => obj! { "on" => self.s.get("soc").get("on").b(), "mute" => self.s.get("soc").get("mute").b(), "all" => self.s.get("soc").get("all").b(), "nick" => self.s.get("soc").get("nick").s(), "code" => self.s.get("soc").get("code").s(), "party" => self.s.get("soc").get("party").s(), "read" => self.s.get("soc").get("read").clone() }, "boost" => self.boosted(), "combo" => self.stat("combo"), "rank" => crate::game::rank(l).2, "sym" => crate::game::rank(l).1, "unsaved" => self.dirty, "rev" => self.rev, "level" => l, "xp" => xp - lo, "of" => hi - lo, "streak" => self.streak(), "ready" => self.s.get("base").get("done").b(), "live" => live.map(|x| obj! { "id" => x.get("id").clone(), "title" => x.get("title").clone(), "state" => x.get("state").clone() }) }
    }
}
/// Question types in a chapter, or in one of its sections (numbered from 1).
pub fn types_for(c: &Ch, sec: usize) -> Vec<&'static T> { let mut v: Vec<&'static T> = vec![]; for (i, s) in c.secs.iter().enumerate() { if sec == 0 || sec == i + 1 { for t in s.1 { if !v.iter().any(|x| x.0 == *t) { v.push(bank::find(t).unwrap()); } } } } v }
pub fn pct(x: f64) -> f64 { rnd(100.0 * x) }
pub fn plural(n: f64, s: &str) -> String { format!("{n} {s}{}", if n == 1.0 { "" } else { "s" }) }
pub fn list<S: AsRef<str>>(a: &[S]) -> String { match a.len() { 0 => String::new(), 1 => a[0].as_ref().into(), n => format!("{} and {}", a[..n - 1].iter().map(|x| x.as_ref()).collect::<Vec<_>>().join(", "), a[n - 1].as_ref()) } }
impl Ch {
    /// The chapter's name, with its book when two chapters share a name.
    pub fn title(&self) -> String { if CHAPTERS.iter().filter(|c| c.name == self.name).count() > 1 { format!("{} ({})", self.name, self.book().short) } else { self.name.into() } }
}
