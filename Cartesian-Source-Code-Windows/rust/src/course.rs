//! What a course is made of. The chapters themselves are in course/maths.rs and course/further.rs; the
//! edition decides which is built in.
use crate::bank;
use std::collections::HashMap;
use std::sync::OnceLock;
#[cfg(not(feature = "fm"))]
mod maths;
#[cfg(not(feature = "fm"))]
pub use maths::*;
#[cfg(feature = "fm")]
mod further;
#[cfg(feature = "fm")]
pub use further::*;

pub struct Book { pub id: &'static str, pub name: &'static str, pub short: &'static str, pub yr: &'static str }
pub fn strand_name(s: &str) -> &'static str { STRANDS.iter().find(|x| x.0 == s).map(|x| x.1).or_else(|| BOOKS.iter().find(|b| b.id == s).map(|b| b.name)).unwrap_or("") }

/// The option modules a student chooses two of. Empty when everyone studies the same content.
pub fn options() -> Vec<&'static Book> { BOOKS.iter().filter(|b| b.yr == "OP").collect() }
/// Edexcel lets a student pair any two first modules, or both modules of one kind.
pub fn pair_ok(a: &str, b: &str) -> bool { a != b && [a, b].iter().all(|m| options().iter().any(|o| o.id == *m)) && ((a.ends_with('1') && b.ends_with('1')) || a[..a.len() - 1] == b[..b.len() - 1]) }
/// Is this chapter part of the course of someone taking these options?
pub fn taken(c: &Ch, mods: &[String]) -> bool { c.book().yr != "OP" || mods.iter().any(|m| m == c.book().id) }

pub type Sec = (&'static str, &'static [&'static str]);
/// One chapter. `pre`: chapters to finish first. `old`: units of the first version, for moving saved progress.
pub struct Ch { pub id: &'static str, pub name: &'static str, pub s: &'static str, pub w: f64, pub pre: &'static [&'static str], pub reward: (&'static str, &'static str), pub spec: &'static str, pub old: &'static [&'static str], pub notes: &'static [&'static str], pub secs: &'static [Sec] }
impl Ch {
    pub fn n(&self) -> &'static str { self.id.split_once('-').unwrap().1 }
    /// Does the chapter belong to this strand, or this book?
    pub fn of(&self, what: &str) -> bool { what.is_empty() || self.s == what || self.book().id == what }
    pub fn book(&self) -> &'static Book { BOOKS.iter().find(|b| b.id == self.id.split_once('-').unwrap().0).unwrap() }
    pub fn yr(&self) -> &'static str { year(self) }
    /// "Pure 1, chapter 3"
    pub fn label(&self) -> String { format!("{}, chapter {}", self.book().short, self.n()) }
    /// Where the chapter sits in the specification.
    pub fn spec_text(&self) -> String { spec(self) }
}
struct Index { ch: HashMap<&'static str, usize>, tpl: HashMap<&'static str, usize>, by: Vec<Vec<&'static bank::T>> }
fn index() -> &'static Index {
    static I: OnceLock<Index> = OnceLock::new();
    I.get_or_init(|| {
        let (mut ch, mut tpl, mut by) = (HashMap::new(), HashMap::new(), vec![]);
        for (i, c) in CHAPTERS.iter().enumerate() { ch.insert(c.id, i); for (_, ts) in c.secs { for t in *ts { tpl.entry(*t).or_insert(i); } } }
        for (i, c) in CHAPTERS.iter().enumerate() { let mut v: Vec<&'static bank::T> = vec![]; for (_, ts) in c.secs { for t in *ts { if tpl[t] == i && !v.iter().any(|x| x.0 == *t) { v.push(bank::find(t).unwrap_or_else(|| panic!("no question type {t}"))); } } } by.push(v); }
        for (t, c) in bank::deep() { tpl.insert(*t, ch[c]); }
        Index { ch, tpl, by }
    })
}
pub fn chapter(id: &str) -> Option<&'static Ch> { index().ch.get(id).map(|&i| &CHAPTERS[i]) }
pub fn ch(id: &str) -> &'static Ch { chapter(id).unwrap_or(&CHAPTERS[0]) }
/// The chapter a question type belongs to.
pub fn chapter_of(tpl: &str) -> &'static Ch { &CHAPTERS[index().tpl.get(tpl).copied().unwrap_or(0)] }
/// The question types whose home is this chapter.
pub fn types_in(id: &str) -> &'static [&'static bank::T] { index().ch.get(id).map_or(&[], |&i| &index().by[i]) }
/// Number (from 1) and name of the section that practises a question type within a chapter.
pub fn section_of(c: &Ch, tpl: &str) -> (usize, &'static str) { c.secs.iter().position(|s| s.1.contains(&tpl)).map_or_else(|| (0, match bank::find(tpl).map_or(0, |t| t.1) { 4 => "Death mode", 5 => "Hades", _ => "" }), |i| (i + 1, c.secs[i].0)) }
/// Does chapter a depend, at any depth, on chapter b?
pub fn needs(a: &str, b: &str) -> bool { ch(a).pre.iter().any(|p| *p == b || needs(p, b)) }

pub const MODES: [(&str, &str, &str); 3] = [("clinic", "Error clinic", "Fresh versions of the question types you got wrong."), ("sprint", "Sprint", "Three minutes of quick questions. Beat your best score."), ("gauntlet", "Gauntlet", "Three lives, and exam questions that keep getting harder.")];
/// Calculator gallery: id, name, rows, parameter range.
pub const CURVES: [(&str, &str, &[&str], [f64; 2]); 11] = [
    ("rose", "Seven-petal rose", &["(6cos(7t)cos(t), 6cos(7t)sin(t))"], TURN), ("wave", "Beating wave", &["y = 3sin(5x)cos(x/2)"], TURN), ("heart", "Heart", &["(x^2+y^2-9)^3 = 9x^2y^3/1.2"], TURN),
    ("cardioid", "Cardioid", &["(3cos(t)(1-cos(t))+2, 3sin(t)(1-cos(t)))"], TURN), ("star", "Five-point star", &["(4cos(2t)+2cos(3t), 4sin(2t)-2sin(3t))"], TURN),
    ("bell", "Bell curve", &["y = 5e^(-x^2/2)", "y = -5xe^(-x^2/2)"], TURN), ("spiral", "Growth spiral", &["(0.2e^(0.15t)cos(t), 0.2e^(0.15t)sin(t))"], [0.0, 24.0]), ("lissajous", "Lissajous knot", &["(6sin(3t), 5sin(4t))"], TURN),
    ("butterfly", "Butterfly", &["(2sin(t)(e^(cos(t))-2cos(4t)), 2cos(t)(e^(cos(t))-2cos(4t)))"], TURN), ("damped", "Damped oscillation", &["y = 6e^(-x/5)cos(3x)", "y = 6e^(-x/5)", "y = -6e^(-x/5)"], TURN),
    ("fountain", "Fountain", &["y = 1.8x - 0.4x^2", "y = -1.8x - 0.4x^2", "y = 3x - 0.9x^2", "y = -3x - 0.9x^2", "y = 6x - 3.1x^2", "y = -6x - 3.1x^2"], TURN)];
pub const TURN: [f64; 2] = [0.0, 2.0 * std::f64::consts::PI];
/// What kind of reward it is, and its name.
pub fn reward_text(r: (&str, &str)) -> (&'static str, String) {
    let n = |a: Option<&str>| a.unwrap_or("").to_string();
    match r.0 { "mode" => ("Game mode", n(MODES.iter().find(|m| m.0 == r.1).map(|m| m.1))), "theme" => ("Theme", n(THEMES.iter().find(|m| m.0 == r.1).map(|m| m.1))), "curve" => ("Calculator curve", n(CURVES.iter().find(|m| m.0 == r.1).map(|m| m.1))), _ => ("Title", r.1.to_string()) }
}

/// The papers someone taking these options sits. "opt1" and "opt2" stand for the modules they chose.
pub struct Sitting { pub id: &'static str, pub lv: &'static str, pub code: String, pub name: String, pub mins: f64, pub marks: f64, pub parts: Vec<(&'static str, f64)> }
pub fn papers(mods: &[String]) -> Vec<Sitting> {
    let book = |k: &'static str| -> &'static str { let i = match k { "opt1" => 0, "opt2" => 1, _ => return k }; mods.get(i).and_then(|m| BOOKS.iter().find(|b| b.id == *m)).map_or(BOOKS[0].id, |b| b.id) };
    PAPERS.iter().map(|p| {
        let parts: Vec<(&'static str, f64)> = p.parts.iter().map(|(k, m)| (book(k), *m)).collect(); let names: Vec<&str> = parts.iter().map(|x| strand_name(x.0)).collect();
        Sitting { id: p.id, lv: p.lv, code: p.code.replace('*', &parts[0].0.to_uppercase()), name: p.name.replace('*', &names.join(" and ")), mins: p.mins, marks: p.marks, parts }
    }).collect()
}

/// Edexcel papers. Times and marks are from the published specifications.
pub struct Paper { pub id: &'static str, pub lv: &'static str, pub code: &'static str, pub name: &'static str, pub mins: f64, pub marks: f64, pub parts: &'static [(&'static str, f64)] }
/// Difficulty changes only which questions are likely: weights for questions rated 1 to 5. A weight of 0 leaves them out.
pub const LEVELS: [(&str, &str, &str, [f64; 5]); 6] = [("baby", "Baby mode", "For those not bothered to do much today.", [6.0, 0.05, 0.0, 0.0, 0.0]), ("easy", "Easier", "More short, direct questions.", [4.0, 1.0, 0.1, 0.0, 0.0]), ("std", "Exam standard", "The usual mix.", [1.0, 1.0, 1.0, 0.0, 0.0]), ("hard", "Harder", "More long, multi-step problems.", [0.1, 1.0, 5.0, 0.0, 0.0]), ("death", "Death mode", "The hardest questions an exam could ask. Double XP.", [0.002, 0.03, 0.6, 30.0, 0.0]), ("hades", "Hades Mode", "Nothing here is on any paper you will ever sit, and all of it can be done. Triple XP.", [0.0005, 0.008, 0.15, 8.0, 40.0])];
pub const SIZES: [(&str, f64, f64, &str); 3] = if crate::edition::FM { [("full", 75.0, 90.0, "Full length"), ("half", 40.0, 48.0, "Half length"), ("short", 20.0, 24.0, "Short")] } else { [("full", 100.0, 120.0, "Full length"), ("half", 50.0, 60.0, "Half length"), ("short", 25.0, 30.0, "Short")] };
pub fn level(id: &str) -> &'static (&'static str, &'static str, &'static str, [f64; 5]) { LEVELS.iter().find(|l| l.0 == id).unwrap_or(&LEVELS[2]) }

pub fn grade_for(pct: f64, lv: &str, mods: &[String]) -> &'static str { let (max, b) = grades(lv, mods); b.iter().find(|g| pct * max / 100.0 >= g.1 - 1e-9).map_or("U", |g| g.0) }
/// The next grade up and how many more marks it needed.
pub fn next_grade(score: f64, marks: f64, lv: &str, mods: &[String]) -> Option<(&'static str, f64)> { let (max, b) = grades(lv, mods); b.iter().filter(|g| score * max < g.1 * marks - 1e-9).last().map(|g| (g.0, (g.1 * marks / max - 1e-9).ceil() - score)) }
