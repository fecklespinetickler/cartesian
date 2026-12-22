//! Mock exams: building papers to an exact mark total, sitting them, marking and results.
use crate::bank::{self, Mark, T};
use crate::course::*;
use crate::feedback;
use crate::json::J;
use crate::maths::{new_seed, now_ms, rnd, Rng};
use crate::quiz::claimed;
use crate::state::*;
use crate::view;
use std::collections::{HashMap, HashSet};

/// A seed whose question carries the marks the type normally has.
pub fn seed_for(t: &T) -> u32 { let m = info(t.0).m; for _ in 0..200 { let s = new_seed(); if bank::make(t, s).marks() == m { return s; } } 1 }

/// Pick question types whose marks add up to exactly `marks`. Each is used once unless the topic is
/// too small. Difficulty only changes which questions are likely to be chosen, never the total.
pub fn pick_exact(chs: &HashSet<&str>, marks: usize, used: &HashSet<&str>, boost: bool, diff: &str, lv: &str, r: &mut Rng) -> Vec<&'static T> {
    let lw = level(diff).3; let pool: Vec<&'static T> = bank::all().filter(|t| lw[t.1 as usize - 1] > 0.0 && chs.contains(chapter_of(t.0).id) && !(lv == "AS" && later(t.0))).collect(); if pool.is_empty() { return vec![]; }
    let home = |t: &T| chapter_of(t.0); let m = |t: &T| info(t.0).m as usize; let mut cnt: HashMap<&str, f64> = HashMap::new(); for t in &pool { *cnt.entry(home(t).id).or_insert(0.0) += 1.0; }
    let cap: usize = pool.iter().map(|t| m(t)).sum(); let mut copies: Vec<(&'static T, f64)> = pool.iter().map(|t| (*t, 0.0)).collect(); let mut c = 1; while (cap * c) as f64 <= marks as f64 * 1.5 + 12.0 { copies.extend(pool.iter().map(|t| (*t, c as f64))); c += 1; }
    let per = ((marks as f64 / 6.0 / cnt.len() as f64).ceil() as usize + 1).max(2); let mut best: Option<(usize, Vec<&'static T>)> = None;
    let sums = |from: &[(&'static T, f64)], top: usize, stop: usize| { let mut dp: Vec<Option<Vec<&'static T>>> = vec![None; top + 1]; dp[0] = Some(vec![]); for (t, _) in from { let k = m(t); for s in (k..=top).rev() { if dp[s].is_none() { if let Some(v) = &dp[s - k] { let mut v = v.clone(); v.push(*t); dp[s] = Some(v); } } } if stop <= top && dp[stop].is_some() { break; } } dp };
    for tries in 0..300 {
        let mut ord: Vec<(f64, (&'static T, f64))> = copies.iter().map(|x| { let t = x.0; let h = home(t); let w = h.w / cnt[h.id] * if t.2 == 'e' { 2.2 } else { 0.8 } * if used.contains(t.0) { 0.01 } else { 1.0 } * if boost { if h.yr() == "A2" { 1.8 } else { 0.8 } } else { 1.0 } * lw[t.1 as usize - 1]; (-(r.next().max(1e-12)).ln() / w + x.1 * 1e6, *x) }).collect(); ord.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut out, mut uc, mut rem, mut rest): (Vec<&'static T>, HashMap<&str, usize>, usize, Vec<_>) = (vec![], HashMap::new(), marks, vec![]);
        for (_, x) in ord { let k = m(x.0); let u = uc.entry(home(x.0).id).or_insert(0); if rem > 22 && k <= rem && *u < per { out.push(x.0); rem -= k; *u += 1; } else { rest.push(x); } } rest.truncate(60);
        if let Some(v) = sums(&rest, rem, rem)[rem].clone() { out.extend(v); let dup = out.len() - out.iter().map(|t| t.0).collect::<HashSet<_>>().len(); if best.as_ref().map_or(true, |b| dup < b.0) { best = Some((dup, out)); } if dup == 0 || tries > 40 { break; } }
    }
    if let Some(b) = best { return b.1; }
    // A narrow topic may have no combination that hits the total: take the closest one instead.
    let mut ord = r.shuffle(copies); ord.sort_by(|a, b| a.1.total_cmp(&b.1)); ord.truncate(60); let dp = sums(&ord, marks + 12, usize::MAX);
    for d in 0..=marks { for s in [marks + d, marks - d] { if s > 0 { if let Some(Some(v)) = dp.get(s) { return v.clone(); } } } } vec![]
}

pub struct Spec<'a> { pub mods: Vec<String>, pub title: String, pub parts: &'a [(&'a str, f64)], pub chs: HashSet<&'a str>, pub mins: f64, pub lv: &'a str, pub kind: &'a str, pub diff: &'a str, pub set: &'a str, pub strict: bool, pub extra: bool, pub boost: bool }
pub fn make_exam(z: &Spec, used: &mut HashSet<&'static str>) -> J {
    let mut r = Rng::new(new_seed()); let mut qs: Vec<J> = vec![]; let mut marks = 0.0;
    for (strand, m) in z.parts {
        let us: HashSet<&str> = z.chs.iter().filter(|c| ch(c).of(strand)).copied().collect(); let ts = pick_exact(&us, *m as usize, used, z.boost, z.diff, z.lv, &mut r); for t in &ts { used.insert(t.0); marks += info(t.0).m; }
        let mut o: Vec<(f64, &T)> = ts.iter().map(|t| (t.1 as f64 + if t.2 == 'e' { 0.6 } else { 0.0 } + r.next() * 1.1, *t)).collect(); o.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t) in o { qs.push(obj! { "tpl" => t.0, "seed" => seed_for(t), "ans" => J::Arr(vec![]), "wk" => "", "t" => 0.0, "sec" => if z.parts.len() > 1 { strand_name(strand) } else { "" } }); }
    }
    let want: f64 = z.parts.iter().map(|p| p.1).sum(); let mins = rnd(z.mins * marks / want * if z.extra { 1.25 } else { 1.0 });
    let mut x = obj! { "id" => format!("{:x}{:08x}", now_ms() as u64, new_seed()), "title" => z.title.as_str(), "kind" => z.kind, "lv" => z.lv, "diff" => z.diff, "mins" => mins, "marks" => marks, "left" => mins * 60.0, "strict" => z.strict, "qs" => qs, "at" => now_ms(), "state" => "ready", "score" => J::Null }; if !z.mods.is_empty() { x.set("mods", z.mods.clone()); } if !z.set.is_empty() { x.set("set", z.set); } x
}
/// Marks won and available for each chapter in a marked paper.
pub fn by_chapter_marks(x: &J) -> J {
    let mut u = J::Obj(vec![]);
    for r in x.get("qs").arr() { let tpl = r.get("tpl").s(); if bank::find(tpl).is_none() { continue; } let c = chapter_of(tpl).id; let m = view::get(tpl, r.get("seed").n()).marks(); let a: f64 = r.get("aw").arr().iter().map(|v| v.n()).sum(); let e = u.entry(c); let (p, q) = (e.at(0).n(), e.at(1).n()); *e = J::from(vec![p + a, q + m]); } u
}
pub fn grade_of(x: &J) -> &'static str { grade_for(100.0 * x.get("score").n() / x.get("marks").n(), x.get("lv").s(), &words(x.get("mods"))) }
pub fn clock(s: f64) -> String { let s = s.max(0.0).ceil() as u64; let (h, m) = (s / 3600, s / 60 % 60); if h > 0 { format!("{h}:{m:02}:{:02}", s % 60) } else { format!("{m}:{:02}", s % 60) } }
/// What a finished paper counts towards.
pub fn feats(x: &J) -> Vec<&'static str> { let g = grade_of(x); let board = x.get("kind").s() == "board"; let mut v = vec!["mocks"]; if x.get("strict").b() { v.push("strict"); } if board && x.get("diff").s() != "baby" && g.starts_with('A') { v.push("gradeA"); } if board && x.get("diff").s() == "hard" && (g.starts_with('A') || g == "B") { v.push("hardB"); } let half = x.get("score").n() >= 0.5 * x.get("marks").n(); match x.get("diff").s() { "death" => { v.push("deathM"); if half { v.push("deathH"); } } "hades" => { v.push("hadesM"); if half { v.push("hadesH"); } if x.get("score").n() == 0.0 { v.push("hades0"); } } "baby" => v.push("babyM"), _ => {} } v }
/// What a difficulty multiplies the XP for a paper by.
fn risk(diff: &str) -> f64 { match diff { "death" => 2.0, "hades" => 3.0, _ => 1.0 } }
fn sum(a: &J) -> f64 { a.arr().iter().map(|v| v.n()).sum() }
fn awarded(x: &J) -> f64 { x.get("qs").arr().iter().map(|r| sum(r.get("aw"))).sum() }
pub fn marks_json(r: &[Mark]) -> Vec<J> { r.iter().map(|z| obj! { "ok" => z.ok, "score" => z.score, "tag" => z.tag.as_str(), "msg" => z.msg.as_str() }).collect() }

impl App {
    pub fn exam(&self, id: &str) -> &J { if id == "challenge" { return &self.chal; } self.s.get("exams").arr().iter().find(|x| x.get("id").s() == id).unwrap_or(&J::Null) }
    pub fn exam_mut(&mut self, id: &str) -> Option<&mut J> { if id == "challenge" { return Some(&mut self.chal); } self.s.entry("exams").arr_mut().iter_mut().find(|x| x.get("id").s() == id) }
    /// The chapters most worth a mock: current mastery together with recent exams.
    pub fn weak_chapters(&self) -> Vec<&'static str> {
        let sc = self.scope(); let tried: Vec<&Ch> = sc.iter().filter(|c| self.mastery(c.id).is_some() && (self.rec(c.id).get("n").n() > 0.0 || self.passed(c.id) || self.status(c) == "open")).copied().collect();
        let score = |c: &Ch| { let m = self.mastery(c.id).unwrap_or(0.0); let e: Vec<&J> = self.s.get("exams").arr().iter().map(|z| z.get("units").get(c.id)).filter(|z| !z.is_null()).collect(); let l = &e[e.len().saturating_sub(3)..]; let (a, b) = l.iter().fold((0.0, 0.0), |t, z| (t.0 + z.at(0).n(), t.1 + z.at(1).n())); if b > 0.0 { (m + a / b) / 2.0 } else { m } };
        let mut v = if tried.is_empty() { sc } else { tried }; v.sort_by(|a, b| score(a).total_cmp(&score(b))); v.truncate(5); v.iter().map(|c| c.id).collect()
    }
    pub fn mocks_view(&self) -> J {
        let row = |x: &J| { let st = x.get("state").s(); let left = if x.get("strict").b() && st == "live" { (x.get("endAt").n() - now_ms()) / 1000.0 } else { x.get("left").n() }; let info = match st { "ready" => format!("{} minutes", x.get("mins").n()), "live" => format!("{} left", clock(left)), "marking" => "ready to mark".into(), _ => String::new() }; obj! { "id" => x.get("id").clone(), "title" => x.get("title").clone(), "state" => st, "diff" => level(x.get("diff").s()).1, "marks" => x.get("marks").clone(), "info" => info, "score" => x.get("score").clone(), "grade" => if st == "done" { grade_of(x) } else { "" }, "at" => x.get("at").clone() } };
        let ex = self.s.get("exams").arr(); let books: Vec<J> = BOOKS.iter().map(|b| obj! { "name" => b.name, "chs" => self.scope().iter().filter(|c| c.book().id == b.id).map(|c| obj! { "id" => c.id, "name" => format!("{} {}", c.n(), c.name) }).collect::<Vec<_>>() }).filter(|b| !b.get("chs").arr().is_empty()).collect();
        obj! { "open" => ex.iter().filter(|x| x.get("state").s() != "done").map(row).collect::<Vec<_>>(), "done" => ex.iter().rev().filter(|x| x.get("state").s() == "done").map(row).collect::<Vec<_>>(), "books" => books, "weak" => self.weak_chapters(),
            "papers" => papers(&self.mods()).into_iter().filter(|p| p.lv == "AS" || self.course() == "A2").map(|p| obj! { "id" => p.id, "lv" => p.lv, "code" => p.code, "name" => p.name, "mins" => p.mins, "marks" => p.marks }).collect::<Vec<_>>(), "levels" => LEVELS.iter().map(|l| obj! { "id" => l.0, "name" => l.1, "about" => l.2 }).collect::<Vec<_>>(), "sizes" => SIZES.iter().map(|z| obj! { "id" => z.0, "marks" => z.1, "mins" => z.2, "name" => z.3 }).collect::<Vec<_>>() }
    }
    /// Create one paper or a whole set. Returns their ids.
    pub fn create(&mut self, o: &J) -> Result<Vec<String>, String> {
        let (kind, diff, strict, extra) = (o.get("kind").s(), level(o.get("diff").s()).0, o.get("strict").b(), self.s.get("extra").b()); let mut made = vec![];
        let mods = self.mods(); if kind == "weak" || kind == "pick" {
            let ts: Vec<&str> = o.get("topics").arr().iter().filter_map(|t| chapter(t.s()).map(|c| c.id)).collect(); if ts.is_empty() { return Err("Choose at least one topic.".into()); }
            let z = SIZES.iter().find(|z| z.0 == o.get("size").s()).unwrap_or(&SIZES[0]); let lv = if ts.iter().any(|t| ch(t).yr() == "A2") { "A2" } else { "AS" }; let names: Vec<String> = ts.iter().map(|t| ch(t).title()).collect();
            let title = format!("{}: {}", if kind == "weak" { "Weaknesses" } else { "Chosen topics" }, if ts.len() > 3 { format!("{} topics", ts.len()) } else { list(&names) });
            made.push(make_exam(&Spec { mods, title, parts: &[("", z.1)], chs: ts.into_iter().collect(), mins: z.2, lv, kind, diff, set: "", strict, extra, boost: false }, &mut HashSet::new()));
        } else {
            let lv = if kind == "as" || self.course() == "AS" { "AS" } else { "A2" }; let want = o.get("paper").s(); let set = if want == "all" { format!("{:x}", now_ms() as u64) } else { String::new() }; let mut used = HashSet::new(); let mut ps: Vec<Sitting> = papers(&mods).into_iter().filter(|p| p.lv == lv && (want == "all" || p.id == want)).collect(); if ps.is_empty() { ps.push(papers(&mods).into_iter().find(|p| p.lv == lv).unwrap()); }
            let cut = if diff == "baby" { 4.0 } else { 1.0 }; // a baby paper is a quarter of the real one
            for p in ps { let parts: Vec<(&str, f64)> = p.parts.iter().map(|s| (s.0, (s.1 / cut).round())).collect(); made.push(make_exam(&Spec { mods: mods.clone(), title: format!("Edexcel {}", p.name), parts: &parts, chs: CHAPTERS.iter().filter(|c| (lv == "A2" || c.yr() == "AS") && taken(c, &mods)).map(|c| c.id).collect(), mins: p.mins / cut, lv, kind: "board", diff, set: &set, strict, extra, boost: lv == "A2" }, &mut used)); }
        }
        let ids = made.iter().map(|x| x.get("id").s().to_string()).collect(); self.s.entry("exams").arr_mut().extend(made); self.save(); Ok(ids)
    }
    pub fn cover_view(&self, id: &str) -> J { let x = self.exam(id); obj! { "id" => id, "title" => x.get("title").clone(), "time" => clock(x.get("mins").n() * 60.0).trim_end_matches(":00").to_string() + if x.get("mins").n() >= 60.0 { " hours" } else { " minutes" }, "extra" => self.s.get("extra").b(), "marks" => x.get("marks").clone(), "n" => x.get("qs").arr().len(), "diff" => level(x.get("diff").s()).1, "level" => x.get("diff").s(), "strict" => x.get("strict").b() } }
    pub fn begin(&mut self, id: &str) { if self.exam(id).get("state").s() == "ready" { match self.exam(id).get("diff").s() { "death" => self.count("deathGo", 1.0), "hades" => self.count("hadesGo", 1.0), _ => {} } } if let Some(x) = self.exam_mut(id) { if x.get("state").s() == "ready" { x.set("state", "live"); x.set("at", now_ms()); if x.get("strict").b() { let l = x.get("left").n(); x.set("endAt", now_ms() + l * 1000.0); } } } self.save(); }
    pub fn paper_view(&self, id: &str) -> J {
        let x = self.exam(id); if x.get("state").s() != "live" { return J::Null; } let unit = x.get("kind").s() == "unit"; let mut secs: Vec<&str> = vec![]; let mut last = "";
        let qs: Vec<J> = x.get("qs").arr().iter().map(|r| {
            let tpl = r.get("tpl").s(); let c = if unit { ch(x.get("u").s()) } else { chapter_of(tpl) }; let mut q = view::question(c, tpl, r.get("seed").n(), &view::strings(r.get("ans"))); let s = r.get("sec").s(); let head = if s != last { secs.push(s); last = s; format!("Section {}: {s}", ["A", "B", "C"][secs.len() - 1]) } else { String::new() };
            q.set("head", head); q.set("wk", r.get("wk").s()); q.set("ink", r.get("ink").s()); q.set("flag", r.get("flag").b()); if unit { q.set("total", auto_marks(&view::get(tpl, r.get("seed").n()))); } else { let m = q.get("m").n(); q.set("total", m); } q
        }).collect();
        obj! { "id" => id, "unit" => unit, "diff" => x.get("diff").s(), "title" => x.get("title").clone(), "marks" => x.get("marks").clone(), "strict" => x.get("strict").b(), "left" => self.time_left(id), "qs" => qs }
    }
    fn time_left(&self, id: &str) -> Option<f64> { let x = self.exam(id); if x.get("strict").b() && x.get("state").s() == "live" { Some(((x.get("endAt").n() - now_ms()) / 1000.0).max(0.0)) } else { x.get("left").num() } }
    /// Store an answer, some working, a sketch or a flag on one question.
    pub fn put(&mut self, id: &str, q: usize, key: &str, p: usize, v: &J) {
        let Some(x) = (if id == "baseline" { self.s.entry_opt("base") } else { self.exam_mut(id) }) else { return }; if id != "baseline" && x.get("state").s() != "live" { return; } let Some(r) = x.entry("qs").arr_mut().get_mut(q) else { return };
        match key { "ans" if p < 8 => { let a = r.entry("ans").arr_mut(); while a.len() <= p { a.push(J::from("")); } a[p] = J::from(v.s()); } "wk" | "ink" if v.s().len() < 400_000 => r.set(key, v.s()), "flag" => r.set("flag", v.b()), _ => {} }
        if id != "challenge" { self.save(); }
    }
    /// Time passing on an open paper: seconds since the last call and the question on screen. True when time is up.
    pub fn tick(&mut self, id: &str, q: usize, secs: f64) -> (f64, bool) {
        let secs = secs.clamp(0.0, 90.0); let Some(x) = self.exam_mut(id) else { return (0.0, false) }; if x.get("state").s() != "live" || x.get("left").is_null() { return (0.0, false); }
        let left = if x.get("strict").b() { ((x.get("endAt").n() - now_ms()) / 1000.0).max(0.0) } else { (x.get("left").n() - secs).max(0.0) }; x.set("left", left); if let Some(r) = x.entry("qs").arr_mut().get_mut(q) { let t = r.get("t").n(); r.set("t", t + secs); } self.save(); (left, left <= 0.0)
    }
    /// How many parts are still blank, for the question asked before handing in.
    pub fn blanks(&self, id: &str) -> f64 { self.exam(id).get("qs").arr().iter().map(|r| { let q = view::get(r.get("tpl").s(), r.get("seed").n()); q.parts.iter().enumerate().filter(|(i, p)| !p.written() && r.get("ans").at(*i).s().trim().is_empty()).count() as f64 }).sum() }
    pub fn submit(&mut self, id: &str, over: bool) {
        let left = self.time_left(id); let Some(x) = self.exam_mut(id) else { return }; if x.get("state").s() != "live" { return; } if let Some(l) = left { x.set("left", l); } x.set("over", over); x.set("state", "marking"); let close = !over && x.get("strict").b() && left.map_or(false, |l| l > 0.0 && l < 60.0);
        for r in x.entry("qs").arr_mut() { let q = view::get(r.get("tpl").s(), r.get("seed").n()); let res = view::mark_all(&q, &view::strings(r.get("ans"))); let aw = view::award(&q, &res); r.set("res", marks_json(&res)); r.set("aw", aw.clone()); r.set("auto", aw); } if close { self.count("last", 1.0); } self.save();
    }
    pub fn so_far(&self, id: &str) -> String { let x = self.exam(id); let t = awarded(x); let m = x.get("marks").n(); format!("{t}/{m}, grade {} so far", grade_for(100.0 * t / m, x.get("lv").s(), &words(x.get("mods")))) }
    pub fn review_view(&self, id: &str) -> J {
        let x = self.exam(id); let qs: Vec<J> = x.get("qs").arr().iter().map(|r| {
            let mut o = self.marked(chapter_of(r.get("tpl").s()), r); let auto = r.get("auto"); let full = sum(auto) >= o.get("m").n(); o.set("full", full);
            for (j, s) in o.entry("sol").arr_mut().iter_mut().enumerate() { let a = auto.at(j).n(); let can = a < s.get("m").n(); s.set("claim", can); s.set("auto", a); } o
        }).collect(); obj! { "id" => id, "title" => x.get("title").clone(), "sofar" => self.so_far(id), "qs" => qs }
    }
    /// Tick or untick a mark-scheme line. Returns the marks for the question.
    pub fn claim(&mut self, id: &str, q: usize, p: usize, n: usize, on: bool) -> f64 {
        let Some(x) = self.exam_mut(id) else { return 0.0 }; if x.get("state").s() != "marking" { return 0.0; } let Some(r) = x.entry("qs").arr_mut().get_mut(q) else { return 0.0 }; let part = view::get(r.get("tpl").s(), r.get("seed").n()).parts.get(p).cloned(); let Some(part) = part else { return 0.0 };
        let k = p.to_string(); let mut t: Vec<usize> = r.get("tk").get(&k).arr().iter().map(|v| v.n() as usize).filter(|v| *v != n).collect(); if on { t.push(n); } let a = claimed(&part, &t, r.get("auto").at(p).n()); r.entry("tk").set(&k, t); r.entry("own").remove(&k); r.entry("aw").arr_mut()[p] = J::from(a); let s = sum(r.get("aw")); self.save(); s
    }
    /// Parts where something was written but no marks were claimed.
    pub fn unclaimed(&self, id: &str) -> f64 { self.exam(id).get("qs").arr().iter().map(|r| { let q = view::get(r.get("tpl").s(), r.get("seed").n()); q.parts.iter().enumerate().filter(|(j, p)| p.written() && (!r.get("ans").at(*j).s().trim().is_empty()) && r.get("tk").get(&j.to_string()).arr().is_empty() && r.get("ai").get(&j.to_string()).is_null() && r.get("own").get(&j.to_string()).is_null()).count() as f64 }).sum() }
    pub fn finish(&mut self, id: &str) {
        let x = self.exam(id).clone(); if x.get("state").s() != "marking" { return; } let u = by_chapter_marks(&x); let score = awarded(&x);
        for r in x.get("qs").arr() { let tpl = r.get("tpl").s(); let q = view::get(tpl, r.get("seed").n()); let res = view::mark_all(&q, &view::strings(r.get("ans"))); let aw: Vec<f64> = r.get("aw").arr().iter().map(|v| v.n()).collect(); self.record(chapter_of(tpl).id, tpl, &q, q.marks(), &res, &aw, 0.3); if crate::quiz::worked(r.get("wk").s(), r.get("ink").s()) { self.count("wk", 1.0); } }
        if let Some(y) = self.exam_mut(id) { y.set("units", u); y.set("score", score); y.set("state", "done"); } for k in feats(&self.exam(id).clone()) { self.count(k, 1.0); } let (d, pc) = (x.get("diff").s(), score / x.get("marks").n().max(1.0)); let far = match d { "death" => (100.0 * pc).floor(), "hades" => (9.0 * pc + 1e-9).floor(), _ => 0.0 }; if far > self.s.get("best").get(d).n() { self.s.entry("best").set(d, far); } // Hades has nine circles, each a ninth of the marks
        self.add_xp((score * 6.0 + 50.0) * risk(d)); self.save();
    }
    pub fn result_view(&self, id: &str, focus: &str) -> J {
        let x = self.exam(id); let (score, marks, lv, mins) = (x.get("score").n(), x.get("marks").n(), x.get("lv").s(), x.get("mins").n()); let rows = feedback::rows(x); let mut us = feedback::by_chapter(&rows); us.sort_by(|a, b| a.pc().total_cmp(&b.pc())); let years: HashSet<&str> = us.iter().map(|u| u.c.yr()).collect();
        let mut opts: Vec<J> = feedback::FOCUS.iter().filter(|f| (f.0 != "AS" && f.0 != "A2") || years.len() > 1).map(|f| obj! { "id" => f.0, "name" => f.1 }).collect(); opts.extend(us.iter().map(|u| obj! { "id" => format!("u:{}", u.c.id), "name" => u.c.title() }));
        let mods = words(x.get("mods")); let up = next_grade(score, marks, lv, &mods).map(|(g, n)| format!("{} would have made it {} {g}.", plural(n, "more mark"), if g.starts_with(['A', 'E']) { "an" } else { "a" })).unwrap_or_default();
        let set: Vec<&J> = self.s.get("exams").arr().iter().filter(|e| !x.get("set").is_null() && e.get("set") == x.get("set")).collect(); let whole = if set.len() > 1 && set.iter().all(|e| e.get("state").s() == "done") { let (a, b) = set.iter().fold((0.0, 0.0), |t, e| (t.0 + e.get("score").n(), t.1 + e.get("marks").n())); format!("Across the whole set: {a} out of {b}, <b>grade {}</b>.", grade_for(100.0 * a / b, lv, &mods)) } else { String::new() };
        let note = format!("Estimated from Edexcel’s June 2026 {} boundaries, which change every year. {}{}", if lv == "AS" { "AS" } else { "A-level" }, match x.get("diff").s() { "baby" => "This was a short paper of the gentlest questions, so do not read much into the grade. ", "easy" => "This was an easier paper, so expect to need more marks than this for the same grade in the real exam. ", "hard" => "This was a harder paper, so the same work on a real one would probably score higher. ", "death" => "No real paper is this hard. The same work on one would score far higher. ", "hades" => "No examiner would be allowed to set this. Any marks at all are something to be proud of. ", _ => "" }, if x.get("kind").s() != "board" { "A real grade covers the whole course, not just these topics." } else { "" });
        obj! { "id" => id, "title" => x.get("title").clone(), "score" => score, "marks" => marks, "pc" => pct(score / marks), "grade" => grade_of(x), "up" => up, "bounds" => { let (max, b) = crate::course::grades(lv, &mods); b.iter().map(|g| obj! { "g" => g.0, "pc" => 100.0 * g.1 / max }).collect::<Vec<_>>() }, "whole" => whole, "note" => note, "time" => format!("{} of {}", clock(mins * 60.0 - x.get("left").n()), clock(mins * 60.0)), "focus" => focus, "opts" => opts, "units" => us.iter().map(|u| obj! { "id" => u.c.id, "name" => u.c.title(), "got" => u.aw, "m" => u.m, "pc" => u.pc() }).collect::<Vec<_>>(), "fb" => feedback::build(x, self, focus) }
    }
    pub fn script_view(&self, id: &str) -> J { let x = self.exam(id); obj! { "id" => id, "title" => x.get("title").clone(), "qs" => x.get("qs").arr().iter().map(|r| self.marked(chapter_of(r.get("tpl").s()), r)).collect::<Vec<_>>() } }
}
