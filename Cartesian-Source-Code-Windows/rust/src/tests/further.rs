//! Cartesian only: every pair of options makes full papers, and AS papers leave out what AS does not need.
use crate::course::*;
use crate::json::J;
use crate::state::*;
use crate::exam::*;
use crate::{api, bank, view};
use std::collections::HashSet;

#[test]
fn option_papers() {
    let ids: Vec<&str> = options().iter().map(|b| b.id).collect(); let (mut n, mut dups, mut pairs) = (0, 0, 0);
    for a in &ids { for b in &ids {
        if !pair_ok(a, b) { continue; } pairs += 1; let mods = vec![a.to_string(), b.to_string()];
        for lv in ["AS", "A2"] { for d in &LEVELS { let mut used = HashSet::new(); for p in papers(&mods).iter().filter(|p| p.lv == lv) {
            let chs: HashSet<&str> = CHAPTERS.iter().filter(|c| taken(c, &mods) && (lv == "A2" || c.yr() == "AS")).map(|c| c.id).collect();
            let x = make_exam(&Spec { mods: mods.clone(), title: p.name.clone(), parts: &p.parts, chs, mins: p.mins, lv, kind: "board", diff: d.0, set: "", strict: false, extra: false, boost: lv == "A2" }, &mut used); n += 1;
            let qs = x.get("qs").arr(); let t: f64 = qs.iter().map(|r| view::get(r.get("tpl").s(), r.get("seed").n()).marks()).sum(); assert_eq!(t, p.marks, "{} {a} {b} {}", p.id, d.0); assert_eq!(x.get("mins").n(), p.mins);
            for r in qs { let id = r.get("tpl").s(); let c = chapter_of(id); assert!(taken(c, &mods), "{id}"); if lv == "AS" { assert!(c.yr() == "AS" && !later(id), "{id} in an AS paper"); } }
            let s: HashSet<&str> = qs.iter().map(|r| r.get("tpl").s()).collect(); dups += qs.len() - s.len(); assert!(!p.name.contains('*') && !p.code.contains('*'), "{} {}", p.name, p.code);
        } } }
        for lv in ["AS", "A2"] { let g = grades(lv, &mods); assert!(g.1.windows(2).all(|w| w[0].1 > w[1].1), "{a} {b}"); }
    } }
    println!("{pairs} pairs of options, {n} papers, {dups} repeated types"); assert!(dups * 5 < n, "{dups} repeats in {n} papers");
}

fn go(a: &mut App, n: &str, o: J) -> J { let v = api::call(a, n, &o).unwrap_or_else(|e| panic!("{n} {}: {e}", o.text())); let t = v.text(); assert!(!t.contains("NaN") && !t.contains("${"), "{n}: {t}"); v }
fn right(q: &J) -> Vec<String> { view::get(q.get("tpl").s(), q.get("seed").n()).parts.iter().map(|p| p.a.canon()).collect() }
/// Every challenge has marks the app can give by itself, and only the written proofs are left out of the baseline.
#[test]
fn markable() {
    assert!(CHAPTERS.iter().all(|c| types_for(c, 0).iter().any(|t| info(t.0).am > 0.0)));
    let out: Vec<&str> = CHAPTERS.iter().filter(|c| !types_in(c.id).iter().any(|t| info(t.0).auto)).map(|c| c.id).collect(); assert_eq!(out, ["cp1-8"]);
}
/// The baseline from start to finish, for every pair of options at AS and A level.
#[test]
fn baselines() {
    let ids: Vec<&str> = options().iter().map(|b| b.id).collect(); let mut n = 0;
    for x in &ids { for y in &ids { if !pair_ok(x, y) { continue; } for lv in ["AS", "A2"] { for how in ["sure", "skip"] {
        let mut a = App::new(J::Null); go(&mut a, "set", obj! { "k" => "course", "v" => lv }); go(&mut a, "set", obj! { "k" => "mods", "v" => vec![*x, *y] }); go(&mut a, "welcome", J::Null); go(&mut a, "baseStart", J::Null); let mut i = 0;
        loop { let v = go(&mut a, "baseline", J::Null); if how == "sure" { for (p, s) in right(v.get("q")).into_iter().enumerate() { go(&mut a, "put", obj! { "id" => "baseline", "q" => v.get("i").n(), "p" => p, "k" => "ans", "v" => s }); } } i += 1; if go(&mut a, "baseNext", obj! { "how" => how }).get("done").b() { break; } assert!(i < 80); }
        let sc = a.base_scope(); assert_eq!(a.scope().len(), sc.len() + 1); if how == "sure" { assert_eq!(i, sc.len()); assert_eq!(a.status(ch("cp1-8")), "open"); assert!(sc.iter().all(|c| a.placed(c.id)), "{x} {y} {lv}"); } go(&mut a, "placed", J::Null); go(&mut a, "course", J::Null); go(&mut a, "home", J::Null); n += 1;
    } } } } println!("{n} baselines");
}
/// Every level's page, sections, practice and challenge, then every mode.
#[test]
fn journey() {
    let mut a = App::new(J::Null); go(&mut a, "baseSkip", J::Null);
    for c in CHAPTERS {
        go(&mut a, "chapter", obj! { "id" => c.id });
        for s in 1..=c.secs.len() { let at = obj! { "id" => c.id, "sec" => s }; go(&mut a, "example", at.clone()); go(&mut a, "lesson", at.clone()); assert!(!go(&mut a, "learnQ", at.clone()).is_null()); go(&mut a, "quizEnd", J::Null); let mut v = go(&mut a, "practice", at); let mut k = 0; while !v.is_null() { let o = obj! { "ans" => right(v.get("q")), "wk" => "", "ink" => "" }; if go(&mut a, "check", o.clone()).get("sol").is_null() { go(&mut a, "check", o); } v = go(&mut a, "quizNext", J::Null); k += 1; } assert_eq!(k, 5); go(&mut a, "quizEnd", J::Null); }
        go(&mut a, "challenge", obj! { "id" => c.id }); let p = go(&mut a, "paper", obj! { "id" => "challenge" }); for (i, q) in p.get("qs").arr().iter().enumerate() { for (j, s) in right(q).into_iter().enumerate() { go(&mut a, "put", obj! { "id" => "challenge", "q" => i, "p" => j, "k" => "ans", "v" => s }); } }
        assert_eq!(go(&mut a, "challengeEnd", J::Null).get("stars").n(), 3.0, "{}", c.id);
    }
    a.add_err(bank::all().next().unwrap().0); go(&mut a, "play", J::Null); go(&mut a, "rewards", J::Null);
    for m in MODES { let mut v = go(&mut a, "mode", obj! { "k" => m.0 }); for _ in 0..12 { if v.is_null() { break; } v = go(&mut a, "check", obj! { "ans" => right(v.get("q")), "wk" => "", "ink" => "" }); if !v.get("sol").is_null() { v = go(&mut a, "quizNext", J::Null); } } go(&mut a, "quizEnd", J::Null); }
}