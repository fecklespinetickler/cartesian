//! Every template, many seeds: the answer is independently right, marks as correct, wrong answers
//! do not, and all the text can be displayed. Set SEEDS for more, BANK to limit by id prefix.
use crate::answer::{mark, Kind, Val};
use crate::bank::{self, Q, T};
use crate::mathml::try_mathml;
use std::collections::{BTreeMap, HashSet};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

/// Remove the tags questions use, leaving < inside maths alone.
fn strip(s: &str) -> String {
    let (mut o, mut r) = (String::new(), s);
    while let Some(a) = r.find('<') {
        let t = r[a + 1..].trim_start_matches('/'); let w: String = t.chars().take_while(|c| c.is_ascii_alphanumeric()).collect(); let tag = ["table", "tr", "td", "th", "svg", "g", "path", "line", "text", "rect", "circle"].contains(&w.as_str()) && matches!(t[w.len()..].chars().next(), Some(' ' | '>' | '/')) || (["b", "i"].contains(&w.as_str()) && t[w.len()..].starts_with('>'));
        if tag { o += &r[..a]; o.push(' '); match r[a..].find('>') { Some(b) => r = &r[a + b + 1..], None => return o } } else { o += &r[..a + 1]; r = &r[a + 1..]; }
    }
    o + r
}
fn text_faults(s: &str) -> Vec<String> {
    let mut f = vec![]; let t = strip(s);
    for b in ["NaN", "Infinity", "undefined", "${", "Some(", ".to_string", "+-", "--", "-+", "++", "+0x", " 1x", "$$$"] { if t.contains(b) { f.push(format!("contains {b:?}")); } }
    if t.matches('$').count() % 2 == 1 { f.push("odd number of $".into()); }
    let t = t.replace("$$", "$"); for (i, m) in t.split('$').enumerate() { if i % 2 == 1 { if m.trim().is_empty() { f.push("empty maths".into()); } if let Err(e) = try_mathml(m, false) { f.push(format!("cannot show {m}: {e}")); } for w in [".00000", ".99999"] { if m.contains(w) { f.push(format!("rounding noise in {m}")); } } } else if m.contains('\\') || m.contains("_{") || m.contains("^{") { f.push(format!("maths outside dollars: {m}")); } }
    f
}
fn faults(t: &T, q: &Q) -> Vec<String> {
    let mut f = vec![]; if !q.v { f.push("independent check failed".into()); }
    f.extend(text_faults(&q.q)); if q.q.is_empty() && q.parts[0].q.is_empty() { f.push("no question".into()); }
    for (i, p) in q.parts.iter().enumerate() {
        let mut g = text_faults(&p.q); for l in &p.ms { g.extend(text_faults(l)); if bank::line_marks(l) == 0.0 { g.push(format!("mark scheme line has no mark: {l}")); } } for o in &p.a.opts { g.extend(text_faults(o)); }
        if p.m < 1.0 || p.m > 10.0 { g.push(format!("{} marks", p.m)); }
        if p.a.kind != Kind::Written && p.a.kind != Kind::Mc { g.extend(text_faults(&format!("$ {}$", p.a.tex()))); }
        if p.a.kind == Kind::Mc { let n = p.a.opts.iter().collect::<HashSet<_>>().len(); if n != p.a.opts.len() || n < 2 { g.push(format!("repeated options {:?}", p.a.opts)); } }
        if p.a.kind != Kind::Written {
            let c = p.a.canon(); let m = mark(&p.a, &c, &p.traps); if !m.ok { g.push(format!("right answer {c} marked wrong: {}", m.msg)); }
            for (w, msg) in &p.traps { g.extend(text_faults(msg)); let w = match w { Val::N(x) => { if !x.is_finite() { continue; } crate::maths::js(*x) } Val::S(s) => s.clone() }; if mark(&p.a, &w, &p.traps).ok { g.push(format!("note: wrong answer {w} is also right")); } }
            for w in ["", "zzz", "1=", "((", "-987.123"] { if mark(&p.a, w, &p.traps).ok { g.push(format!("{w:?} marked right")); } }
        }
        f.extend(g.into_iter().map(|x| format!("part {}: {x}", i + 1)));
    }
    let _ = t; f
}

#[test]
fn every_question() {
    let n: u32 = std::env::var("SEEDS").ok().and_then(|s| s.parse().ok()).unwrap_or(60); let only = std::env::var("BANK").unwrap_or_default();
    let ts: Vec<&T> = bank::all().filter(|t| only.is_empty() || only.split(',').any(|p| t.0.starts_with(p))).collect(); let ids: HashSet<_> = bank::all().map(|t| t.0).collect(); assert_eq!(ids.len(), bank::all().count(), "template ids must be unique");
    let (next, out) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    let workers = std::thread::available_parallelism().map_or(2, |c| c.get().saturating_sub(1).max(1));
    std::thread::scope(|s| for _ in 0..workers { s.spawn(|| loop {
        let Some(t) = ts.get(next.fetch_add(1, Ordering::Relaxed)) else { break }; let mut bad: BTreeMap<String, (u32, u32)> = BTreeMap::new(); let (mut seen, mut dead) = (HashSet::new(), 0);
        for seed in 1..=n { match std::panic::catch_unwind(|| { let q = bank::make(t, seed); (faults(t, &q), q) }) { Ok((f, q)) => { seen.insert(q.q.clone() + &q.parts.iter().map(|p| p.q.as_str()).collect::<String>()); for x in f { let k = x.chars().take(230).collect::<String>(); let key: String = k.chars().filter(|c| !c.is_ascii_digit()).take(34).collect(); let _ = &key; bad.entry(key).or_insert((0, seed)).0 += 1; } } Err(_) => dead += 1 } }
        if dead > 0 { bad.insert("crashed".into(), (dead, 0)); } if seen.len() < 2 { bad.insert(format!("only {} different questions", seen.len()), (1, 0)); }
        let det: Vec<String> = bad.iter().map(|(k, (c, seed))| { let full = if *seed > 0 { faults(t, &bank::make(t, *seed)).into_iter().find(|x| x.chars().take(230).filter(|c| !c.is_ascii_digit()).take(34).collect::<String>() == *k).unwrap_or_default() } else { k.clone() }; format!("  {}x seed {seed}: {}", c, full.chars().take(260).collect::<String>()) }).collect();
        if !det.is_empty() { out.lock().unwrap().insert(t.0, det); }
    }); });
    let out = out.into_inner().unwrap(); for (id, d) in &out { println!("{id}"); for l in d { println!("{l}"); } }
    println!("{} templates x {n} seeds, {} with something to look at", ts.len(), out.len());
    assert!(out.values().flatten().all(|l| l.contains("note:")), "some questions have faults");
}

/// Print questions for reading: SHOW=prefix,prefix cargo test show_questions -- --nocapture
#[test]
fn show_questions() {
    let Ok(only) = std::env::var("SHOW") else { return }; let seed = std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(3);
    let c = |s: &str| { let mut s = s.to_string(); while let Some(a) = s.find("<svg") { let b = s[a..].find("</svg>").unwrap(); s.replace_range(a..a + b + 6, "[diagram]"); } strip(&s.replace("</td><", " | <").replace("</th><", " | <").replace("</tr>", " / ")) };
    for t in bank::all().filter(|t| only.split(',').any(|p| t.0.starts_with(p))) { let q = bank::make(t, seed); println!("## {} {}", t.0, c(&q.q)); for p in &q.parts { println!(" ({}) {} => {}{}", p.m, c(&p.q), p.a.tex(), if p.a.kind == Kind::Mc { format!(" {:?}", p.a.opts) } else { String::new() }); println!("      {}", p.ms.join(" | ")); } }
}
