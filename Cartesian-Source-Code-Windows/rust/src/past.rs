//! Real past papers. Pearson owns the papers, so none of their questions are in here: only which papers exist,
//! where Pearson keeps them, how long they last, what someone scored and what that was worth that year.
use crate::course::*;
use crate::edition::FM;
use crate::json::J;
use crate::maths::*;
use crate::state::*;

const BOUNDS: &str = include_str!("../lessons/bounds.txt");
/// Series: id (year and month), name, Pearson's label for it, and whether its papers can be found there one at a time.
const SERIES: [(&str, &str, &str, bool); 9] = [("2606", "June 2026", "June-2026", true), ("2506", "June 2025", "June-2025", true), ("2406", "June 2024", "June-2024", true), ("2306", "June 2023", "June-2023", true), ("2206", "June 2022", "June-2022", false), ("2111", "Autumn 2021", "November-2021", false), ("2010", "Autumn 2020", "October-2020", false), ("1906", "June 2019", "June-2019", false), ("1806", "June 2018", "June-2018", false)];
const PAGE: &str = "https://qualifications.pearson.com/en/qualifications/edexcel-a-levels/mathematics-2017.coursematerials.html#filterQuery=category:Pearson-UK:Category%2FExam-materials&filterQuery=category:Pearson-UK:Exam-Series%2F";
/// XP for a whole paper, the first time. A part mark earns that part of it.
const XP: f64 = 200.0;

/// Was this course examined in this series? The first full A level in Further Maths was in 2019.
fn sat(s: &str, lv: &str) -> bool { !(FM && lv == "A2" && s == "1806") }
/// The boundaries of one series, or the newest ones when those are not known. The last value says which.
fn bounds(s: &str, lv: &str, mods: &[String]) -> (f64, Vec<(&'static str, f64)>, bool) {
    let code = match (FM, lv == "AS") { (true, true) => "8FM0", (true, false) => "9FM0", (false, true) => "8MA0", _ => "9MA0" }; let pair = mods.join("+"); let names: &[&str] = if lv == "AS" { &["A", "B", "C", "D", "E"] } else { &["A*", "A", "B", "C", "D", "E"] }; let max = if lv == "AS" { 160.0 } else { 300.0 };
    for l in BOUNDS.lines() { let f: Vec<&str> = l.split(' ').collect(); if f[0] == code && f[1] == s && (f[2] == "all" || f[2] == pair) { return (max, names.iter().copied().zip(f[3..].iter().filter_map(|x| x.parse().ok())).collect(), true); } }
    let (m, b) = grades(lv, mods); (m, b.to_vec(), false)
}
fn grade(got: f64, of: f64, b: &(f64, Vec<(&'static str, f64)>, bool)) -> &'static str { b.1.iter().find(|g| got * b.0 >= g.1 * of - 1e-9).map_or("U", |g| g.0) }
/// Pearson's page for a paper: one link for each booklet.
fn links(s: &(&str, &str, &str, bool), p: &Sitting) -> J {
    let one = |name: &str, unit: &str| obj! { "name" => name, "url" => format!("{PAGE}{}{}", s.2, if s.3 { format!("&filterQuery=category:Pearson-UK:Unit%2F{unit}") } else { String::new() }) }; if !s.3 { return J::Arr(vec![one("Find it at Pearson", "")]); }
    let opt = |b: &str| match (p.lv == "AS", b) { (false, "fp1") => "9FM0-3A", (false, "fs1") => "9FM0-3B", (false, "fm1") => "9FM0-3C", (false, "d1") => "9FM0-3D", (false, "fp2") => "9FM0-4A", (false, "fs2") => "9FM0-4B", (false, "fm2") => "9FM0-4C", (false, "d2") => "9FM0-4D", (_, "fp1") => "8FM0-21", (_, "fp2") => "8FM0-22", (_, "fs1") => "8FM0-23", (_, "fs2") => "8FM0-24", (_, "fm1") => "8FM0-25", (_, "fm2") => "8FM0-26", (_, "d1") => "8FM0-27", _ => "8FM0-28" };
    let l: Vec<(&str, &str)> = match (FM, p.id) { (false, "p1") => vec![("", "9MA0-01")], (false, "p2") => vec![("", "9MA0-02")], (false, "p3") => vec![("Statistics", "9MA0-31"), ("Mechanics", "9MA0-32")], (false, "a1") => vec![("", "8MA0-01")], (false, _) => vec![("Statistics", "8MA0-21"), ("Mechanics", "8MA0-22")], (true, "p1") => vec![("", "9FM0-01")], (true, "p2") => vec![("", "9FM0-02")], (true, "a1") => vec![("", "8FM0-01")], _ => p.parts.iter().map(|x| (strand_name(x.0), opt(x.0))).collect() };
    J::Arr(l.iter().map(|(n, u)| one(if n.is_empty() { "Open at Pearson" } else { n }, u)).collect())
}

impl App {
    fn past_find(&self, k: &str) -> Option<(&'static (&'static str, &'static str, &'static str, bool), Sitting)> { let (s, p) = k.split_once('-')?; let s = SERIES.iter().find(|x| x.0 == s)?; papers(&self.mods()).into_iter().find(|x| x.id == p && sat(s.0, x.lv)).map(|p| (s, p)) }
    /// Every sitting of one paper, oldest first.
    fn past_runs(&self, k: &str) -> Vec<&J> { self.s.get("past").arr().iter().filter(|x| x.get("k").s() == k).collect() }
    /// The list: each series with its papers, how each went, and the grade for a set that is finished.
    pub fn past_view(&self) -> J {
        let mods = self.mods(); let all = papers(&mods); let as_only = self.s.get("course").s() == "AS"; let best = |k: &str| self.past_runs(k).iter().map(|x| x.get("got").n() / x.get("of").n()).fold(f64::NAN, f64::max);
        let list: Vec<J> = ["A2", "AS"].iter().filter(|lv| !(as_only && **lv == "A2")).flat_map(|lv| SERIES.iter().filter(|s| sat(s.0, lv)).map(|s| {
            let b = bounds(s.0, lv, &mods); let ps: Vec<&Sitting> = all.iter().filter(|p| p.lv == *lv).collect(); let mut sum = 0.0; let mut full = 0.0; let mut n = 0;
            let rows: Vec<J> = ps.iter().map(|p| { let k = format!("{}-{}", s.0, p.id); let r = best(&k); if !r.is_nan() { n += 1; sum += r * p.marks; } full += p.marks; obj! { "k" => k.as_str(), "name" => p.name.as_str(), "code" => p.code.as_str(), "marks" => p.marks, "mins" => p.mins, "links" => links(s, p), "best" => if r.is_nan() { J::Null } else { J::Num((r * p.marks).round()) }, "grade" => if r.is_nan() { "" } else { grade(r, 1.0, &b) }, "runs" => self.past_runs(&k).len() } }).collect();
            obj! { "id" => s.0, "lv" => *lv, "name" => s.1, "papers" => rows, "done" => n, "of" => ps.len(), "sum" => sum.round(), "max" => full, "grade" => if n == ps.len() { grade(sum.round(), full, &b) } else { "" }, "known" => b.2, "bounds" => b.1.iter().map(|g| obj! { "g" => g.0, "m" => g.1 }).collect::<Vec<_>>(), "locked" => s.0 == "2606" && today() < 20908 }
        }).collect::<Vec<_>>()).collect();
        let now = self.s.get("pastNow"); let now = if now.get("k").s().is_empty() { J::Null } else { self.past_find(now.get("k").s()).map_or(J::Null, |(s, p)| obj! { "k" => now.get("k").s(), "name" => format!("{} {}", s.1, p.name), "left" => now.get("left").n() }) };
        obj! { "list" => list, "now" => now, "n" => self.stat("papers") }
    }
    /// The paper on the desk: starts its clock the first time.
    pub fn past_sit(&mut self, k: &str) -> Result<J, String> {
        let (s, p) = self.past_find(k).ok_or("That paper is not in your course.")?; let whole = p.mins * 60.0 * if self.s.get("extra").b() { 1.25 } else { 1.0 };
        if self.s.get("pastNow").get("k").s() != k { self.s.set("pastNow", obj! { "k" => k, "left" => whole, "on" => false }); self.save(); }
        let n = self.s.get("pastNow"); Ok(obj! { "k" => k, "series" => s.1, "name" => p.name.as_str(), "code" => p.code.as_str(), "marks" => p.marks, "whole" => whole, "left" => n.get("left").n(), "on" => n.get("on").b(), "links" => links(s, &p), "extra" => self.s.get("extra").b() })
    }
    pub fn past_tick(&mut self, left: f64, on: bool) -> J { let n = self.s.entry("pastNow"); if n.get("k").s().is_empty() { return J::Bool(false); } let was = n.get("left").n(); n.set("left", left.clamp(-3600.0, was.max(0.0))); n.set("on", on); self.dirty = true; J::Bool(true) }
    pub fn past_drop(&mut self) -> J { self.s.set("pastNow", J::Null); self.save(); J::Bool(true) }
    /// Keep a mark.
    pub fn past_mark(&mut self, k: &str, got: f64) -> Result<J, String> {
        let (s, p) = self.past_find(k).ok_or("That paper is not in your course.")?; if !got.is_finite() || got < 0.0 || got > p.marks || got.fract() != 0.0 { return Err(format!("Type a whole number from 0 to {}.", p.marks)); }
        let first = self.past_runs(k).is_empty(); let was_a = self.past_runs(k).iter().any(|x| x.get("g").s().starts_with('A')); let b = bounds(s.0, p.lv, &self.mods()); let g = grade(got, p.marks, &b); let n = self.s.get("pastNow"); let timed = n.get("k").s() == k; let used = if timed { (p.mins * 60.0 * if self.s.get("extra").b() { 1.25 } else { 1.0 } - n.get("left").n()).max(0.0) } else { 0.0 };
        let l = self.s.entry("past").arr_mut(); l.push(obj! { "k" => k, "got" => got, "of" => p.marks, "g" => g, "at" => now_ms(), "secs" => used.round() }); if l.len() > 300 { l.remove(0); } self.s.set("pastNow", J::Null);
        self.tally("papers", k); if g.starts_with('A') && !was_a { self.count("ppA", 1.0); } let xp = if first { (XP * got / p.marks).round() } else { 0.0 }; if xp > 0.0 { self.add_xp(xp); }
        let up = b.1.iter().filter(|x| got * b.0 < x.1 * p.marks - 1e-9).last().map(|x| (x.0, (x.1 * p.marks / b.0 - 1e-9).ceil() - got)); self.save();
        Ok(obj! { "k" => k, "name" => format!("{} {}", s.1, p.name), "got" => got, "of" => p.marks, "pc" => (100.0 * got / p.marks).round(), "grade" => g, "series" => s.1, "known" => b.2, "xp" => xp, "secs" => used, "up" => up.map_or(String::new(), |(g, n)| format!("{} would have made it {} {g}.", plural(n, "more mark"), if g.starts_with(['A', 'E']) { "an" } else { "a" })), "bounds" => b.1.iter().map(|x| obj! { "g" => x.0, "m" => (x.1 * p.marks / b.0).ceil(), "pc" => 100.0 * x.1 / b.0 }).collect::<Vec<_>>() })
    }
}

#[cfg(test)]
pub fn check() {
    for l in BOUNDS.lines().skip(2) { let f: Vec<&str> = l.split(' ').collect(); let a = f[0].starts_with('8'); assert_eq!(f.len(), if a { 8 } else { 9 }, "{l}"); let v: Vec<f64> = f[3..].iter().map(|x| x.parse().unwrap()).collect(); assert!(v.windows(2).all(|w| w[0] > w[1] + 5.0) && v[0] <= if a { 160.0 } else { 300.0 }, "{l}"); assert!(f[2] == "all" || f[2].contains('+')); }
    let mut a = App::new(J::Null); for lv in ["A2", "AS"] { let mods = a.mods(); for s in SERIES { if sat(s.0, lv) { let b = bounds(s.0, lv, &mods); assert_eq!(b.1.len(), if lv == "AS" { 5 } else { 6 }); assert_eq!(grade(1.0, 1.0, &b), b.1[0].0); assert_eq!(grade(0.0, 1.0, &b), "U"); } } let (m, g) = grades(lv, &mods); let n = bounds("2606", lv, &mods); assert_eq!((m, g.to_vec(), true), n, "June 2026 differs from the boundaries used for mocks"); }
    let v = a.past_view(); let k = v.get("list").arr()[1].get("papers").arr()[0].get("k").s().to_string(); assert_eq!(a.past_sit(&k).unwrap().get("left").n() % 60.0, 0.0); a.past_tick(1000.0, true); assert!(a.past_mark(&k, 1000.0).is_err() && a.past_mark(&k, 1.5).is_err()); let r = a.past_mark(&k, 74.0).unwrap(); assert!(r.get("xp").n() > 0.0); assert_eq!(a.stat("papers"), 1.0); assert_eq!(a.past_mark(&k, 74.0).unwrap().get("xp").n(), 0.0); assert_eq!(a.stat("papers"), 1.0); assert!(a.past_view().get("now").is_null()); assert!(a.past_sit("9999-p1").is_err() && a.past_sit("nonsense").is_err());
}
