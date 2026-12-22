//! The course map: every chapter and section has questions, and the route can always be finished.
use crate::bank;
use crate::course::*;
use crate::edition::FM;
use crate::mathml::try_mathml;
use std::collections::HashSet;

#[test]
fn course_map() {
    let mut bad: Vec<String> = vec![]; let ids: HashSet<&str> = CHAPTERS.iter().map(|c| c.id).collect();
    let total = if FM { 73 } else { 45 }; assert_eq!(CHAPTERS.len(), total); assert_eq!(ids.len(), total);
    for (b, n) in if FM { vec![] } else { vec![("p1", 14), ("s1", 11), ("p2", 12), ("s2", 8)] } { let v: Vec<String> = CHAPTERS.iter().filter(|c| c.book().id == b).map(|c| c.n().to_string()).collect(); assert_eq!(v, (1..=n).map(|i| i.to_string()).collect::<Vec<_>>(), "{b}"); }
    let mut seen = HashSet::new(); let mut secs = 0;
    for c in CHAPTERS {
        for (name, ts) in c.secs { secs += 1; if ts.is_empty() { bad.push(format!("{} {name}: no questions", c.id)); } for t in *ts { seen.insert(*t); if bank::find(t).is_none() { bad.push(format!("{} {name}: {t} does not exist", c.id)); } } }
        if types_in(c.id).len() < 2 { bad.push(format!("{} has only {} question types of its own", c.id, types_in(c.id).len())); }
        for p in c.pre { if !ids.contains(p) { bad.push(format!("{} needs {p}", c.id)); } if c.yr() == "AS" && ch(p).yr() != "AS" { bad.push(format!("{} (AS) needs A-level {p}", c.id)); } if needs(p, c.id) { bad.push(format!("{} and {p} need each other", c.id)); } }
        if reward_text(c.reward).1.is_empty() { bad.push(format!("{} reward {:?}", c.id, c.reward)); }
        let st = c.spec_text(); if !st.contains('(') { bad.push(st); }
        for n in c.notes { for (i, m) in n.split('$').enumerate() { if i % 2 == 1 { if let Err(e) = try_mathml(m, false) { bad.push(format!("{}: {e} in {m}", c.id)); } } else if m.contains('\\') { bad.push(format!("{}: maths outside dollars: {m}", c.id)); } } }
    }
    // every section has a walkthrough, and all of its maths can be drawn
    for c in CHAPTERS { let Some(l) = crate::lessons::lessons().get(c.id) else { bad.push(format!("{} has no lesson", c.id)); continue }; if l.topics.len() != c.secs.len() { bad.push(format!("{}: {} topics for {} sections", c.id, l.topics.len(), c.secs.len())); } if l.hook.is_empty() { bad.push(format!("{} has no hook", c.id)); }
        for (i, t) in l.topics.iter().enumerate() { if t.idea.is_empty() || t.steps.len() < 2 || t.watch.is_empty() || t.why.is_empty() || t.check.is_empty() || t.deep.more.is_empty() || t.deep.ask.is_empty() || t.deep.lines.len() < 2 || t.deep.lines.iter().any(|l| l.0.is_empty() || l.1.is_empty()) || t.deep.slips.len() < 2 || t.deep.exam.is_empty() { bad.push(format!("{}.{} is incomplete", c.id, i + 1)); } }
        for s in l.topics.iter().flat_map(|t| t.steps.iter().copied().chain([t.idea, t.watch, t.why, t.check, t.deep.more, t.deep.ask, t.deep.exam]).chain(t.deep.lines.iter().flat_map(|l| [l.0, l.1])).chain(t.deep.slips.iter().copied())).chain([l.hook]).chain(crate::state::types_for(c, 0).iter().filter_map(|t| crate::lessons::kinds().get(t.0)).flat_map(|k| k.steps.iter().copied().chain([k.look, k.watch]))) { if s.matches('$').count() % 2 == 1 { bad.push(format!("{}: odd dollars in {s}", c.id)); } for (i, m) in s.split('$').enumerate() { if i % 2 == 1 { if let Err(e) = try_mathml(m, false) { bad.push(format!("{}: {e} in {m}", c.id)); } } else if m.contains('\\') || m.contains('~') || m.contains(";;") || m.contains("=>") || m.contains("**") { bad.push(format!("{}: stray marks in {m}", c.id)); } } } }
    // and a guide to every kind of question in it
    for t in &seen { match crate::lessons::kinds().get(*t) { Some(k) if !k.look.is_empty() && !k.steps.is_empty() && !k.watch.is_empty() => {} _ => bad.push(format!("{t} has no guide")) } }
    for k in crate::lessons::kinds().keys() { if !seen.contains(*k) { bad.push(format!("a guide for {k}, which is in no section")); } }
    crate::arcade::check(); crate::past::check();
    for id in crate::lessons::lessons().keys() { if !ids.contains(id) { bad.push(format!("lesson for {id}, which does not exist")); } }
    for (t, c) in bank::deep() { if bank::find(t).map_or(true, |t| t.1 < 4) || chapter(c).is_none() || seen.contains(t) { bad.push(format!("{t} should be a deep question with a home")); } }
    for t in bank::all() { if t.1 > 3 && !bank::deep().any(|d| d.0 == t.0) { bad.push(format!("{} has no home", t.0)); } if t.1 <= 3 && !seen.contains(t.0) { bad.push(format!("{} is in no section", t.0)); } }
    let r: HashSet<_> = CHAPTERS.iter().map(|c| c.reward).collect(); assert_eq!(r.len(), total, "rewards must differ");
    for lv in ["AS", "A2"] { let sc: Vec<&Ch> = CHAPTERS.iter().filter(|c| lv == "A2" || c.yr() == "AS").collect(); let mut d: HashSet<&str> = HashSet::new(); for _ in 0..total { for c in &sc { if c.pre.iter().all(|p| d.contains(p)) { d.insert(c.id); } } } assert_eq!(d.len(), sc.len(), "route {lv}"); }
    println!("{total} chapters, {secs} sections, {} question types; own types per chapter: {}", seen.len(), CHAPTERS.iter().map(|c| format!("{} {}", c.id, types_in(c.id).len())).collect::<Vec<_>>().join(", "));
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}