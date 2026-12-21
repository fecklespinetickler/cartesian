//! Cartesian only: every pair of options makes full papers, and AS papers leave out what AS does not need.
use crate::course::*;
use crate::exam::*;
use crate::view;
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