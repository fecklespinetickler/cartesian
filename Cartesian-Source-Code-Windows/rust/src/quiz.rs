//! Baseline test, practice sets, game modes and chapter challenges.
use crate::bank::{self, Mark, T};
use crate::course::*;
use crate::json::J;
use crate::maths::{new_seed, now_ms, rnd, Rng};
use crate::mathml::rich;
use crate::state::*;
use crate::view;
use std::collections::HashSet;

pub struct Cur { pub tpl: &'static str, pub seed: f64, pub ans: Vec<String>, pub wk: String, pub ink: String, pub res: Vec<Mark>, pub auto: Vec<f64>, pub aw: Vec<f64>, pub ticks: Vec<Vec<usize>>, /** what Gemini said about each written part */ pub ai: Vec<J>, /** marks the student set themselves */ pub own: Vec<Option<f64>>, pub hint: bool, pub warned: bool }
pub struct Quiz { pub kind: String, pub ch: &'static str, pub sec: usize, pub name: String, pub total: usize, pub end_at: f64, pub lives: Option<i32>, pub score: f64, pub list: Vec<&'static T>, pub pool: Vec<&'static T>, pub i: usize, pub cur: Option<Cur>, pub log: Vec<(f64, f64)>, pub earned: f64 }
/// What the two hardest kinds of question multiply XP by.
fn risk(tpl: &str) -> f64 { match bank::find(tpl).map_or(0, |t| t.1) { 4 => 2.0, 5 => 3.0, _ => 1.0 } }
impl Quiz { fn scored(&self) -> bool { ["sprint", "gauntlet"].contains(&self.kind.as_str()) } fn home(&self, tpl: &str) -> &'static Ch { if self.ch.is_empty() { chapter_of(tpl) } else { ch(self.ch) } } }

pub fn pick_w<'a, T>(a: &'a [T], r: &mut Rng, w: impl Fn(&T) -> f64) -> &'a T { let mut s = a.iter().map(&w).sum::<f64>() * r.next(); for x in a { s -= w(x); if s <= 0.0 { return x; } } &a[a.len() - 1] }

impl App {
    // ------------------------------------------------------------ baseline
    /// The levels the baseline asks about: those with a question the app can mark by itself. Written proofs are left out.
    pub fn base_scope(&self) -> Vec<&'static Ch> { self.scope().into_iter().filter(|c| types_in(c.id).iter().any(|t| info(t.0).auto && t.0 != "dat-lds")).collect() }
    pub fn base_start(&mut self) {
        if !self.s.get("base").is_null() { return; } let mut r = Rng::new(new_seed());
        let qs: Vec<J> = self.base_scope().iter().map(|c| {
            let ts: Vec<&T> = types_in(c.id).iter().filter(|t| info(t.0).auto && t.0 != "dat-lds").copied().collect(); let core: Vec<&T> = ts.iter().filter(|t| t.2 == 'c' && info(t.0).m <= 5.0).copied().collect(); let pool = if core.is_empty() { ts } else { core };
            obj! { "u" => c.id, "tpl" => r.pick(&pool).0, "seed" => new_seed(), "ans" => J::Arr(vec![]), "st" => "" }
        }).collect();
        self.s.set("base", obj! { "done" => false,  "i" => 0.0, "at" => now_ms(), "qs" => qs }); self.save();
    }
    /// Start from the first level of every book instead.
    pub fn base_skip(&mut self) { if !self.s.get("base").get("done").b() { self.s.set("base", obj! { "done" => true, "skipped" => true, "i" => 0.0, "at" => now_ms(), "qs" => J::Arr(vec![]) }); self.save(); } }
    pub fn base_view(&self) -> J { let b = self.s.get("base"); let i = b.get("i").n() as usize; let r = b.get("qs").at(i); obj! { "i" => i, "n" => b.get("qs").arr().len(), "wk" => r.get("wk").s(), "ink" => r.get("ink").s(), "q" => view::question(ch(r.get("u").s()), r.get("tpl").s(), r.get("seed").n(), &view::strings(r.get("ans"))) } }
    /// Returns false when nothing was entered.
    pub fn base_next(&mut self, how: &str) -> bool {
        let b = self.s.entry("base"); let i = b.get("i").n() as usize; let r = b.entry("qs").arr_mut().get_mut(i); let Some(r) = r else { return true };
        if how != "skip" && r.get("ans").arr().iter().all(|a| a.s().trim().is_empty()) { return false; }
        r.set("st", how); let u = r.get("u").s().to_string(); let qs = b.entry("qs").arr_mut(); if how == "skip" { for q in qs.iter_mut() { if q.get("st").s().is_empty() && needs(q.get("u").s(), &u) { q.set("st", "auto"); } } }
        let mut k = i + 1; while k < qs.len() && qs[k].get("st").s() == "auto" { k += 1; } let end = k >= qs.len(); b.set("i", k); if end { self.base_finish(); } self.save(); true
    }
    fn base_finish(&mut self) {
        let mut qs = self.s.get("base").get("qs").clone();
        for x in qs.arr_mut() {
            let u = x.get("u").s().to_string(); let st = x.get("st").s().to_string(); if st == "skip" || st == "auto" { if self.mastery(&u).is_none() { self.rec_mut(&u).set("m", 0.0); } x.set("pc", J::Null); continue; }
            let tpl = x.get("tpl").s().to_string(); let q = view::get(&tpl, x.get("seed").n()); let res = view::mark_all(&q, &view::strings(x.get("ans"))); let aw = view::award(&q, &res); let pc = aw.iter().sum::<f64>() / q.marks(); x.set("pc", pc);
            let full = pc >= 0.999; let r = self.rec_mut(&u); r.set("m", if full { 1.0 } else { pc * if st == "sure" { 0.7 } else { 0.45 } + if pc < 0.6 { 0.1 } else { 0.0 } }); if full || (pc >= 0.6 && st == "sure") { r.set("placed", true); }
            for m in &res { if !m.ok && !m.tag.is_empty() { self.add_tag(&m.tag); } } if pc < 1.0 { self.add_err(&tpl); }
        }
        let b = self.s.entry("base"); b.set("qs", qs); b.set("done", true); self.add_xp(100.0);
    }
    pub fn placed_view(&self) -> J {
        let qs = self.s.get("base").get("qs").arr(); let name = |x: &J| ch(x.get("u").s()).title(); let sel = |f: &dyn Fn(&J) -> bool| qs.iter().filter(|x| f(x)).map(name).collect::<Vec<_>>(); let pc = |x: &J| x.get("pc").num();
        let areas: Vec<J> = STRANDS.iter().map(|(s, n)| { let v: Vec<f64> = qs.iter().filter(|x| ch(x.get("u").s()).s == *s).filter_map(pc).collect(); obj! { "name" => *n, "n" => v.len(), "pc" => if v.is_empty() { 0.0 } else { v.iter().sum::<f64>() / v.len() as f64 } } }).collect();
        let all: Vec<J> = qs.iter().filter(|x| pc(x).is_some()).map(|x| self.marked(ch(x.get("u").s()), x)).collect(); let n = self.next_chapter();
        obj! { "n" => qs.len(), "placed" => sel(&|x| self.placed(x.get("u").s())).len(), "next" => obj! { "id" => n.id, "name" => n.title(), "label" => n.label() }, "areas" => areas, "wrong" => list(&sel(&|x| x.get("st").s() == "sure" && pc(x).map_or(false, |p| p < 0.6))), "lucky" => list(&sel(&|x| x.get("st").s() == "guess" && pc(x).map_or(false, |p| p >= 0.6))), "all" => all }
    }
    /// A finished question with marks, scheme and the student's working. Marks awarded by hand are kept.
    pub fn marked(&self, c: &Ch, r: &J) -> J {
        let ans = view::strings(r.get("ans")); let (tpl, seed) = (r.get("tpl").s(), r.get("seed").n()); let q = view::get(tpl, seed); let res = view::mark_all(&q, &ans); let au = view::award(&q, &res); let aw: Vec<f64> = if r.get("aw").is_null() { au.clone() } else { r.get("aw").arr().iter().map(|x| x.n()).collect() };
        obj! { "q" => view::question(c, tpl, seed, &ans), "sol" => q.parts.iter().enumerate().map(|(i, p)| { let mut s = view::solution(p, &res[i], aw[i]); let k = i.to_string(); s.set("ai", r.get("ai").get(&k).clone()); s.set("own", r.get("own").get(&k).clone()); s.set("ticks", r.get("tk").get(&k).clone()); s }).collect::<Vec<_>>(), "got" => aw.iter().sum::<f64>(), "m" => q.marks(), "wk" => view::working(r.get("wk").s()), "wkt" => r.get("wk").s(), "ink" => r.get("ink").s() }
    }

    // ------------------------------------------------------------ practice and game modes
    pub fn practice(&mut self, id: &str, sec: usize) {
        let c = ch(id); let mut r = Rng::new(new_seed()); let mut ts: Vec<(f64, &T)> = types_for(c, sec).into_iter().map(|t| (self.s.get("types").get(t.0).n() + 0.5 * r.next(), t)).collect(); ts.sort_by(|a, b| a.0.total_cmp(&b.0)); // least secure first
        let mut l: Vec<&T> = (0..5).map(|i| ts[i % ts.len()].1).collect(); l.sort_by_key(|t| (t.1, t.2 == 'e'));
        let name = if sec > 0 { format!("{}.{sec} {}", c.n(), c.secs[sec - 1].0) } else { c.title() }; self.start(Quiz { ch: c.id, sec, name, total: l.len(), list: l, ..blank("practice") });
    }
    /// One question on a section, to end its walkthrough: of the kind asked for, or a gentle one.
    pub fn learn_question(&mut self, id: &str, sec: usize, want: &str) {
        let c = ch(id); let sec = sec.clamp(1, c.secs.len()); let ts = types_for(c, sec); let mut r = Rng::new(new_seed()); let t: &'static T = *pick_w(&ts, &mut r, |t: &&'static T| if ts.iter().any(|u| u.0 == want) { if t.0 == want { 1.0 } else { 0.0 } } else { (if info(t.0).auto { 1.0 } else { 0.02 }) * (if t.2 == 'c' { 3.0 } else { 1.0 }) / t.1 as f64 });
        self.start(Quiz { ch: c.id, sec, name: c.secs[sec - 1].0.to_string(), total: 1, list: vec![t], ..blank("learn") });
    }
    /// Question types got wrong that are still part of the course being taken.
    pub fn waiting(&self) -> Vec<&'static T> { let sc = self.scope(); self.s.get("errs").arr().iter().filter_map(|x| bank::find(x.get("tpl").s())).filter(|t| sc.iter().any(|c| c.id == chapter_of(t.0).id)).collect() }
    pub fn mode(&mut self, k: &str) -> Result<(), String> {
        if !self.owned("mode").contains(&k) { return Err("That mode is still locked.".into()); } let name = MODES.iter().find(|m| m.0 == k).unwrap().1.to_string(); let mut r = Rng::new(new_seed());
        if k == "clinic" { let mut e = r.shuffle(self.waiting()); e.truncate(5); if e.is_empty() { return Err("No errors waiting. Come back after your next practice or mock.".into()); } self.start(Quiz { name, total: e.len(), list: e, ..blank(k) }); return Ok(()); }
        let mut open: HashSet<&str> = self.scope().iter().filter(|c| self.status(c) != "locked").map(|c| c.id).collect(); if open.is_empty() { open.insert(CHAPTERS[0].id); }
        let pool: Vec<&'static T> = bank::all().filter(|t| t.1 <= 3 && open.contains(chapter_of(t.0).id) && info(t.0).auto && (k == "gauntlet" || (info(t.0).n == 1 && info(t.0).m <= 4.0))).collect();
        self.start(Quiz { name, total: usize::MAX, pool, end_at: if k == "sprint" { now_ms() + 180000.0 } else { 0.0 }, lives: if k == "gauntlet" { Some(3) } else { None }, ..blank(k) }); Ok(())
    }
    fn start(&mut self, q: Quiz) { self.quiz = Some(q); self.deal(); }
    fn deal(&mut self) {
        let z = self.quiz.as_mut().unwrap(); let mut r = Rng::new(new_seed());
        let t = match z.kind.as_str() {
            "sprint" => { let last = z.list.last().map(|t| t.0); *pick_w(&z.pool, &mut r, |t| if Some(t.0) == last { 0.0 } else if t.2 == 'c' { 2.0 } else { 1.0 }) }
            "gauntlet" => { let want = (1 + z.i / 3).min(3) as u8; let c: Vec<&T> = z.pool.iter().filter(|t| t.1 == want && !z.list.iter().any(|u| u.0 == t.0)).copied().collect(); r.pick(if c.is_empty() { &z.pool } else { &c }) }
            _ => z.list[z.i],
        };
        if z.scored() { z.list.push(t); }
        z.cur = Some(Cur { tpl: t.0, seed: new_seed() as f64, ans: vec![], wk: String::new(), ink: String::new(), res: vec![], auto: vec![], aw: vec![], ticks: vec![], ai: vec![], own: vec![], hint: false, warned: false });
    }
    /// The screen for the question in play, or null when there is none.
    pub fn quiz_view(&self) -> J {
        let Some(z) = &self.quiz else { return J::Null }; let Some(c) = &z.cur else { return J::Null }; let q = view::get(c.tpl, c.seed); let done = !c.res.is_empty();
        let mut o = obj! { "kind" => z.kind.as_str(), "ch" => z.ch, "name" => z.name.as_str(), "i" => z.i, "total" => if z.total == usize::MAX { 0 } else { z.total }, "score" => z.score, "lives" => z.lives.map(|l| l as f64), "left" => if z.end_at > 0.0 { Some(((z.end_at - now_ms()) / 1000.0).max(0.0)) } else { None }, "q" => view::question(z.home(c.tpl), c.tpl, c.seed, &c.ans), "wk" => c.wk.as_str(), "ink" => c.ink.as_str(), "hint" => if c.hint && !done { rich(view::strip_code(&q.parts[0].ms[0])) } else { String::new() }, "last" => z.i + 1 >= z.total || z.lives == Some(0) };
        if done { o.set("sol", q.parts.iter().enumerate().map(|(i, p)| { let mut s = view::solution(p, &c.res[i], c.aw[i]); s.set("ai", c.ai[i].clone()); s.set("own", c.own[i]); s.set("claim", !z.scored() && c.auto[i] < p.m); s.set("ticks", c.ticks[i].clone()); s }).collect::<Vec<_>>()); o.set("wkh", view::working(&c.wk)); let got = c.aw.iter().sum::<f64>(); let after = self.combo_after(got >= q.marks(), c.hint); o.set("got", got); o.set("xp", rnd(worth(got, c.hint, after) * risk(c.tpl) * if self.boosted() > 0.0 { crate::social::BOOST } else { 1.0 })); o.set("boost", self.boosted()); o.set("combo", after); o.set("mult", boost(after)); } else { o.set("combo", self.stat("combo")); }
        o
    }
    pub fn quiz_hint(&mut self) { if let Some(c) = self.quiz.as_mut().and_then(|z| z.cur.as_mut()) { c.hint = true; } }
    /// Mark the question in play. Asks once before marking something it cannot read.
    pub fn quiz_check(&mut self, ans: Vec<String>, wk: &str, ink: &str) {
        let Some(z) = self.quiz.as_mut() else { return }; let scored = z.scored(); let timed = z.end_at > 0.0; let Some(c) = z.cur.as_mut() else { return }; if !c.res.is_empty() { return; } let lucky = ans.iter().any(|a| a.trim() == "42");
        c.ans = ans; c.wk = wk.into(); c.ink = ink.into(); let q = view::get(c.tpl, c.seed); let res = view::mark_all(&q, &c.ans);
        if !timed && !c.warned { if let Some(x) = res.iter().find(|x| x.tag == "syntax") { c.warned = true; let m = format!("{} Fix it, or press Check again to mark it as it is.", x.msg); self.toast(m, ""); return; } }
        c.auto = view::award(&q, &res); c.aw = c.auto.clone(); c.ticks = vec![vec![]; res.len()]; c.ai = vec![J::Null; res.len()]; c.own = vec![None; res.len()]; let full = c.aw.iter().sum::<f64>() >= q.marks(); c.res = res; if lucky { self.count("a42", 1.0); } let Some(z) = self.quiz.as_mut() else { return };
        if scored { if full { z.score += 1.0; } else if let Some(l) = z.lives.as_mut() { *l -= 1; } }
        if timed && full { self.quiz_next(); }
    }
    /// Tick a mark-scheme line shown in the working. Returns the marks for that part.
    pub fn quiz_tick(&mut self, p: usize, n: usize, on: bool) -> f64 {
        let Some(z) = self.quiz.as_mut() else { return 0.0 }; if z.scored() { return 0.0; } let Some(c) = z.cur.as_mut() else { return 0.0 }; if p >= c.ticks.len() { return 0.0; }
        c.own[p] = None; c.ticks[p].retain(|x| *x != n); if on { c.ticks[p].push(n); } let q = view::get(c.tpl, c.seed); c.aw[p] = claimed(&q.parts[p], &c.ticks[p], c.auto[p]); c.aw[p]
    }
    pub fn quiz_next(&mut self) { self.bank_question(); let z = self.quiz.as_mut().unwrap(); z.i += 1; if z.i >= z.total || z.lives == Some(0) || (z.end_at > 0.0 && now_ms() >= z.end_at) { z.cur = None; } else { self.deal(); } }
    pub(crate) fn bank_question(&mut self) {
        let Some(z) = self.quiz.as_mut() else { return }; let Some(c) = z.cur.take() else { return }; if c.res.is_empty() { return; } let q = view::get(c.tpl, c.seed); let got: f64 = c.aw.iter().sum(); let home = z.home(c.tpl).id; z.log.push((got, q.marks()));
        let combo = self.combo_after(got >= q.marks(), c.hint); self.s.entry("stat").set("combo", combo); self.peak("bestCombo", combo); if worked(&c.wk, &c.ink) { self.count("wk", 1.0); } let xp = rnd(worth(got, c.hint, combo) * risk(c.tpl) * self.use_boost()); if let Some(z) = self.quiz.as_mut() { z.earned += xp; }
        self.record(home, c.tpl, &q, q.marks(), &c.res, &c.aw, 0.3); self.add_xp(xp);
    }
    /// Finish, whether or not every question was answered. Null if nothing was.
    pub fn quiz_end(&mut self, focus: bool) -> J {
        self.bank_question(); let Some(z) = self.quiz.take() else { return J::Null }; if z.log.is_empty() && !z.scored() { return obj! { "none" => true, "ch" => z.ch, "kind" => z.kind }; }
        let (g, m) = z.log.iter().fold((0.0, 0.0), |a, l| (a.0 + l.0, a.1 + l.1)); let mut line = String::new(); let mut best = false;
        if z.scored() { let b = self.s.get("best").get(&z.kind).n(); best = z.score > b; line = format!("{} {}. {} ", plural(z.score, "question"), if z.kind == "sprint" { "right" } else { "cleared" }, if best { "A new best!".into() } else { format!("Your best is {b}.") }); if best { self.s.entry("best").set(&z.kind, z.score); } }
        let all = z.log.len() == z.total && z.log.iter().all(|l| l.0 >= l.1); if z.kind == "practice" && z.log.len() == z.total { self.count("sets", 1.0); if all { self.count("perfect", 1.0); } if focus { self.count("focus", 1.0); } } if z.kind == "clinic" && all { self.count("clinic", 1.0); }
        line += &format!("{g} of {m} marks, {} XP earned.", z.earned); let pc = if m > 0.0 { g / m } else { 0.0 }; self.save();
        let next = if z.ch.is_empty() { "" } else if pc >= 0.8 { if z.sec > 0 { "That section is in good shape. Move on to the next one, or take the chapter challenge." } else { "That is solid. Take the challenge while it is fresh." } } else if pc >= 0.5 { "Getting there. One more set on this should do it." } else { "Go back over the worked example, then try another set." };
        let c = chapter(z.ch); let more = c.filter(|c| z.sec > 0 && z.sec < c.secs.len()).map(|c| obj! { "sec" => z.sec + 1, "name" => format!("{}.{} {}", c.n(), z.sec + 1, c.secs[z.sec].0) });
        obj! { "kind" => z.kind, "ch" => z.ch, "sec" => z.sec, "name" => z.name, "line" => line, "pc" => pc, "got" => g, "m" => m, "best" => best, "perfect" => all, "xp" => z.earned, "advice" => next, "more" => more }
    }

    // ------------------------------------------------------------ chapter challenge
    pub fn challenge(&mut self, id: &str) {
        let c = ch(id); let mut r = Rng::new(new_seed()); let mut ts: Vec<&T> = r.shuffle(types_for(c, 0).into_iter().filter(|t| info(t.0).am > 0.0).collect()); ts.sort_by_key(|t| t.2 != 'e');
        let (mut out, mut m, mut i): (Vec<&T>, f64, usize) = (vec![], 0.0, 0); while (m < 14.0 || out.len() < 3) && out.len() < 6 { let t = ts[i % ts.len()]; out.push(t); m += info(t.0).am; i += 1; } out.sort_by_key(|t| t.1);
        let qs: Vec<J> = out.iter().map(|t| obj! { "tpl" => t.0, "seed" => crate::exam::seed_for(t), "ans" => J::Arr(vec![]), "wk" => "", "t" => 0.0 }).collect();
        self.chal = obj! { "id" => "challenge", "kind" => "unit", "u" => c.id, "title" => format!("{} challenge", c.title()), "marks" => m, "state" => "live", "qs" => qs };
    }
    pub fn challenge_finish(&mut self) -> J {
        let mut x = std::mem::take(&mut self.chal); let u = x.get("u").s().to_string(); let c = ch(&u); let had = self.stars(&u); let open = |a: &App| a.scope().iter().filter(|z| a.status(z) != "locked").map(|z| z.id).collect::<Vec<_>>(); let before = open(self); let mut score = 0.0; let mut all = vec![];
        for r in x.entry("qs").arr_mut() {
            let tpl = r.get("tpl").s().to_string(); let q = view::get(&tpl, r.get("seed").n()); let res = view::mark_all(&q, &view::strings(r.get("ans"))); let aw = view::award(&q, &res); score += aw.iter().sum::<f64>(); self.record(&u, &tpl, &q, auto_marks(&q), &res, &aw, 0.35); if worked(r.get("wk").s(), r.get("ink").s()) { self.count("wk", 1.0); } all.push(self.marked(c, r));
        }
        let marks = x.get("marks").n(); let pc = score / marks; let stars = if pc >= 0.999 { 3.0 } else if pc >= 0.85 { 2.0 } else if pc >= 0.7 { 1.0 } else { 0.0 }; let first = stars > 0.0 && had == 0.0; let r = self.rec_mut(&u); let m = r.get("m").n(); if stars > had { r.set("stars", stars); } if stars >= 3.0 { r.remove("by"); } if first { r.set("at1", now_ms()); r.set("m", m.max(0.7)); }
        self.add_xp(score * 12.0 + if first { 150.0 } else { 0.0 }); let opened: Vec<J> = if first { open(self).into_iter().filter(|z| *z != u && !before.contains(z)).map(|z| obj! { "id" => z, "name" => ch(z).title(), "label" => ch(z).label() }).collect() } else { vec![] };
        self.save(); let rw = reward_text(c.reward);
        obj! { "u" => u.as_str(), "name" => c.title(), "score" => score, "marks" => marks, "stars" => stars, "first" => first, "reward" => obj! { "kind" => c.reward.0, "id" => c.reward.1, "what" => rw.0, "name" => rw.1 }, "opened" => opened, "all" => all }
    }
}
/// How much a combo multiplies XP, and what a question earns.
pub fn boost(combo: f64) -> f64 { if combo >= 10.0 { 1.5 } else if combo >= 5.0 { 1.25 } else if combo >= 3.0 { 1.1 } else { 1.0 } }
fn worth(got: f64, hint: bool, combo: f64) -> f64 { rnd(got * if hint { 6.0 } else { 10.0 } * boost(combo)) }
pub fn worked(wk: &str, ink: &str) -> bool { wk.trim().len() > 2 || ink.len() > 20 }
fn blank(kind: &str) -> Quiz { Quiz { kind: kind.into(), ch: "", sec: 0, name: String::new(), total: 0, end_at: 0.0, lives: None, score: 0.0, list: vec![], pool: vec![], i: 0, cur: None, log: vec![], earned: 0.0 } }
/// Marks for a part once the student has ticked the scheme lines their working shows. Working alone
/// cannot earn full marks when the final answer was wrong.
pub fn claimed(p: &bank::Part, ticks: &[usize], auto: f64) -> f64 { let v: f64 = ticks.iter().filter_map(|n| p.ms.get(*n)).map(|l| bank::line_marks(l)).sum(); if p.written() { v.min(p.m) } else { auto.max(v.min(p.m - 1.0)) } }
