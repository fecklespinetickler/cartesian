//! Walkthroughs: for every topic an idea and why it works, a method, how to check, and a guide to every kind of question on it.
//! The words are in lessons/*.txt, one line for each section of a chapter:
//!   # chapter id
//!   ! why the chapter matters
//!   the idea ~ a step ;; another step ~ what to watch out for
//! and in lessons/*kinds*.txt, for each section in order and then for each question type:
//!   = why it works ~ how to check an answer
//! and in lessons/*deep*.txt, for each section in order:
//!   more about it ~ a question ~ a line of working => the reason for it ;; another ~ a slip ;; another ~ what the exam asks
//! and for each question type, in the kinds files:
//!   type ~ what it looks like ~ a step ;; another step ~ where the marks go or get lost
use crate::course::*;
use crate::json::J;
use crate::mathml::rich;
use crate::state::*;
use std::collections::HashMap;
use std::sync::OnceLock;

#[cfg(not(feature = "fm"))]
const TEXT: [&str; 1] = [include_str!("../lessons/maths.txt")];
#[cfg(feature = "fm")]
const TEXT: [&str; 2] = [include_str!("../lessons/further1.txt"), include_str!("../lessons/further2.txt")];
#[cfg(not(feature = "fm"))]
const GUIDE: [&str; 2] = [include_str!("../lessons/kinds1.txt"), include_str!("../lessons/kinds2.txt")];
#[cfg(feature = "fm")]
const GUIDE: [&str; 2] = [include_str!("../lessons/fkinds1.txt"), include_str!("../lessons/fkinds2.txt")];
#[cfg(not(feature = "fm"))]
const DEEP: [&str; 2] = [include_str!("../lessons/deep1.txt"), include_str!("../lessons/deep2.txt")];
#[cfg(feature = "fm")]
const DEEP: [&str; 2] = [include_str!("../lessons/fdeep1.txt"), include_str!("../lessons/fdeep2.txt")];
/// XP for learning a topic, the first time.
const XP: f64 = 20.0;

#[derive(Default)]
pub struct Topic { pub idea: &'static str, pub steps: Vec<&'static str>, pub watch: &'static str, pub why: &'static str, pub check: &'static str, pub deep: Deep }
/// The longer explanation: more about the idea, an example with a reason for each line, common slips and what the exam asks.
#[derive(Default)]
pub struct Deep { pub more: &'static str, pub ask: &'static str, pub lines: Vec<(&'static str, &'static str)>, pub slips: Vec<&'static str>, pub exam: &'static str }
/// How to recognise and answer one kind of question.
pub struct Kind { pub look: &'static str, pub steps: Vec<&'static str>, pub watch: &'static str }
#[derive(Default)]
pub struct Lesson { pub hook: &'static str, pub topics: Vec<Topic> }
fn lines(t: &'static [&'static str]) -> impl Iterator<Item = &'static str> { t.iter().flat_map(|t| t.lines()).map(|l| l.trim().trim_start_matches('\u{feff}')).filter(|l| !l.is_empty()) }
fn steps(s: &'static str) -> Vec<&'static str> { s.split(" ;; ").map(str::trim).filter(|s| !s.is_empty()).collect() }
/// The guide to each question type, by its id.
pub fn kinds() -> &'static HashMap<&'static str, Kind> {
    static K: OnceLock<HashMap<&'static str, Kind>> = OnceLock::new();
    K.get_or_init(|| lines(&GUIDE).filter(|l| !l.starts_with("# ") && !l.starts_with("= ")).map(|l| { let mut f = l.split(" ~ "); (f.next().unwrap_or(""), Kind { look: f.next().unwrap_or(""), steps: steps(f.next().unwrap_or("")), watch: f.next().unwrap_or("") }) }).collect())
}
pub fn lessons() -> &'static HashMap<&'static str, Lesson> {
    static L: OnceLock<HashMap<&'static str, Lesson>> = OnceLock::new();
    L.get_or_init(|| {
        let mut m: HashMap<&'static str, Lesson> = HashMap::new(); let mut at = "";
        for l in lines(&TEXT) {
            if let Some(id) = l.strip_prefix("# ") { at = id.trim(); m.entry(at).or_default(); continue; }
            let x = m.entry(at).or_default(); if let Some(h) = l.strip_prefix("! ") { x.hook = h; continue; }
            let mut f = l.split(" ~ "); x.topics.push(Topic { idea: f.next().unwrap_or(""), steps: steps(f.next().unwrap_or("")), watch: f.next().unwrap_or(""), ..Topic::default() });
        }
        let mut n = 0;
        for l in lines(&GUIDE) { if let Some(id) = l.strip_prefix("# ") { at = id.trim(); n = 0; } else if let Some(w) = l.strip_prefix("= ") { if let Some(t) = m.get_mut(at).and_then(|x| x.topics.get_mut(n)) { (t.why, t.check) = w.split_once(" ~ ").unwrap_or((w, "")); } n += 1; } }
        for l in lines(&DEEP) {
            if let Some(id) = l.strip_prefix("# ") { at = id.trim(); n = 0; continue; }
            let mut f = l.split(" ~ "); let d = Deep { more: f.next().unwrap_or(""), ask: f.next().unwrap_or(""), lines: steps(f.next().unwrap_or("")).into_iter().map(|s| s.split_once(" => ").unwrap_or((s, ""))).collect(), slips: steps(f.next().unwrap_or("")), exam: f.next().unwrap_or("") };
            if let Some(t) = m.get_mut(at).and_then(|x| x.topics.get_mut(n)) { t.deep = d; } n += 1;
        }
        m
    })
}

impl App {
    /// Has this section (numbered from 1) been learned?
    pub fn learned(&self, id: &str, sec: usize) -> bool { self.rec(id).get("ls").arr().iter().any(|x| x.n() == sec as f64) }
    pub fn learned_in(&self, c: &Ch) -> usize { (1..=c.secs.len()).filter(|s| self.learned(c.id, *s)).count() }
    /// The first topic not learned yet, from a chapter onwards and then from the start.
    fn next_topic(&self, from: &str) -> Option<(&'static Ch, usize)> {
        let sc = self.scope(); let k = sc.iter().position(|c| c.id == from).unwrap_or(0);
        sc[k..].iter().chain(&sc[..k]).find_map(|c| (1..=c.secs.len()).find(|s| !self.learned(c.id, *s)).map(|s| (*c, s)))
    }
    fn topic(&self, t: Option<(&'static Ch, usize)>) -> J { t.map_or(J::Null, |(c, s)| obj! { "id" => c.id, "sec" => s, "name" => c.secs[s - 1].0, "no" => format!("{}.{s}", c.n()), "ch" => c.title(), "label" => c.label(), "hook" => rich(lessons().get(c.id).map_or("", |l| l.hook)) }) }
    /// Everything there is to learn, and where to carry on.
    pub fn learn_view(&self) -> J {
        let sc = self.scope(); let here = self.next_chapter(); let (mut n, mut all) = (0, 0);
        let books: Vec<J> = BOOKS.iter().filter_map(|b| {
            let chs: Vec<J> = sc.iter().filter(|c| c.book().id == b.id).map(|c| { let l = self.learned_in(c); n += l; all += c.secs.len(); obj! { "id" => c.id, "n" => c.n(), "name" => c.name, "status" => self.status(c), "full" => self.full(c.id), "learned" => l, "secs" => c.secs.iter().enumerate().map(|(i, s)| obj! { "name" => s.0, "on" => self.learned(c.id, i + 1) }).collect::<Vec<_>>() } }).collect();
            if chs.is_empty() { None } else { Some(obj! { "id" => b.id, "name" => b.name, "short" => b.short, "chs" => chs }) }
        }).collect();
        obj! { "n" => n, "of" => all, "books" => books, "next" => self.topic(self.next_topic(here.id)) }
    }
    /// One topic's walkthrough.
    pub fn lesson(&self, c: &'static Ch, sec: usize) -> J {
        let sec = sec.clamp(1, c.secs.len()); let l = &lessons()[c.id]; let t = &l.topics[sec - 1];
        obj! { "id" => c.id, "n" => c.n(), "ch" => c.title(), "book" => c.book().name, "hook" => rich(l.hook), "sec" => sec, "name" => c.secs[sec - 1].0, "idea" => rich(t.idea), "steps" => t.steps.iter().map(|s| rich(s)).collect::<Vec<_>>(), "watch" => rich(t.watch), "why" => rich(t.why), "check" => rich(t.check), "more" => rich(t.deep.more), "ask" => rich(t.deep.ask), "lines" => t.deep.lines.iter().map(|(a, b)| J::from(vec![J::from(rich(a)), J::from(rich(b))])).collect::<Vec<_>>(), "slips" => t.deep.slips.iter().map(|s| rich(s)).collect::<Vec<_>>(), "exam" => rich(t.deep.exam), "notes" => c.notes.iter().map(|x| rich(x)).collect::<Vec<_>>(), "done" => self.learned(c.id, sec),
            "secs" => c.secs.iter().enumerate().map(|(i, s)| obj! { "name" => s.0, "on" => self.learned(c.id, i + 1) }).collect::<Vec<_>>(),
            "kinds" => types_for(c, sec).iter().filter_map(|t| kinds().get(t.0).map(|k| obj! { "tpl" => t.0, "look" => rich(k.look), "steps" => k.steps.iter().map(|s| rich(s)).collect::<Vec<_>>(), "watch" => rich(k.watch), "m" => info(t.0).m, "hard" => t.1 >= 3 })).collect::<Vec<_>>() }
    }
    /// Finish a topic. Gives what comes next.
    pub fn learn_done(&mut self, c: &'static Ch, sec: usize) -> J {
        let sec = sec.clamp(1, c.secs.len()); if self.quiz.as_ref().map_or(false, |z| z.kind == "learn") { self.bank_question(); self.quiz = None; }
        let first = !self.learned(c.id, sec); if first { self.rec_mut(c.id).entry("ls").arr_mut().push(J::from(sec)); self.count("learnt", 1.0); self.add_xp(XP); }
        let whole = first && self.learned_in(c) == c.secs.len(); if whole { self.toasts.push(obj! { "kind" => "quest", "msg" => format!("{}: every topic learned", c.title()), "sub" => "Practise it next, then take the challenge." }); }
        let more = (sec + 1..=c.secs.len()).chain(1..sec).find(|s| !self.learned(c.id, *s)).map(|s| (c, s)); self.save();
        obj! { "first" => first, "xp" => if first { XP } else { 0.0 }, "whole" => whole, "next" => self.topic(more), "after" => self.topic(self.next_topic(c.id)) }
    }
}
/// Chapters with every topic learned.
pub fn chapters_learned(a: &App) -> f64 { CHAPTERS.iter().filter(|c| a.learned_in(c) == c.secs.len()).count() as f64 }
