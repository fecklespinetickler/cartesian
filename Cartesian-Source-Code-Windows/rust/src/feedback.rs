//! Personalised exam feedback. It reasons from how each part was marked (what kind of error, which
//! section, how long it took) and from the student's own history. Everything happens on this computer.
use crate::course::*;
use crate::json::J;
use crate::maths::{fixed, rnd};
use crate::mathml::rich;
use crate::state::*;
use crate::view;
use std::collections::HashSet;

pub const SLIPS: [(&str, &str, &str); 10] = [
    ("sign", "sign errors", "Write the negative in brackets when you substitute, and re-read each line for signs before moving on."),
    ("factor", "a missing factor", "Check for a lost half, or a 2 from the chain rule or a double angle."),
    ("rounding", "rounding", "Keep full calculator values until the last line, then round once."),
    ("units", "units or powers of ten", "Convert everything to SI units before you start the calculation."),
    ("form", "not giving an exact answer", "If the question says “exact”, leave surds, fractions, π, e and ln in your answer."),
    ("constant", "the constant of integration", "Write + c the moment you integrate without limits."),
    ("strict", "strict or inclusive inequalities", "Match the symbol in the question: &lt; stays strict, ≤ includes the end point."),
    ("extra", "solutions that should be rejected", "Test each solution in the original equation and against the interval."),
    ("incomplete", "missing solutions", "For trig, list every value in the adjusted interval. For quadratics and modulus, expect two."),
    ("syntax", "answers the app could not read", "Check the preview under the box before moving on.")];
pub const FOCUS: [(&str, &str); 5] = [("all", "Whole exam"), ("weak", "My weaknesses"), ("tech", "Exam technique"), ("AS", "AS content"), ("A2", "A2 content")];
pub fn slip(tag: &str) -> Option<&'static (&'static str, &'static str, &'static str)> { SLIPS.iter().find(|s| s.0 == tag) }
pub fn cap(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str()) }

/// One row per question part, with everything the feedback needs to know about it.
#[derive(Clone)]
pub struct Row { pub i: usize, pub name: String, pub c: &'static Ch, pub sec: usize, pub d: u8, pub m: f64, pub aw: f64, pub tag: String, pub msg: String, pub blank: bool, pub ms: Vec<String> }
impl Row { fn lost(&self) -> bool { self.aw < self.m } }
pub struct Unit { pub c: &'static Ch, pub m: f64, pub aw: f64, pub refs: Vec<String>, pub secs: Vec<usize> }
impl Unit { pub fn pc(&self) -> f64 { self.aw / self.m } fn lost(&self) -> f64 { self.m - self.aw } }

pub fn rows(x: &J) -> Vec<Row> {
    let mut o = vec![];
    for (i, r) in x.get("qs").arr().iter().enumerate() {
        let tpl = r.get("tpl").s(); let c = chapter_of(tpl); let q = view::get(tpl, r.get("seed").n()); let many = q.parts.len() > 1; let d = crate::bank::find(tpl).unwrap().1;
        for (j, p) in q.parts.iter().enumerate() { let z = r.get("res").at(j); o.push(Row { i, name: format!("Q{}{}", i + 1, if many { format!("({})", view::LET[j]) } else { String::new() }), c, sec: section_of(c, tpl).0, d, m: p.m, aw: r.get("aw").at(j).n(), tag: z.get("tag").s().into(), msg: z.get("msg").s().into(), blank: r.get("ans").at(j).s().trim().is_empty(), ms: p.ms.clone() }); }
    } o
}
pub fn by_chapter(rows: &[Row]) -> Vec<Unit> {
    let mut v: Vec<Unit> = vec![];
    for r in rows { let k = v.iter().position(|u| u.c.id == r.c.id).unwrap_or_else(|| { v.push(Unit { c: r.c, m: 0.0, aw: 0.0, refs: vec![], secs: vec![] }); v.len() - 1 }); let u = &mut v[k]; u.m += r.m; u.aw += r.aw; if r.lost() { u.refs.push(r.name.clone()); if r.sec > 0 && !u.secs.contains(&r.sec) { u.secs.push(r.sec); } } } v
}
fn lost_first(u: &mut [Unit]) { u.sort_by(|a, b| b.lost().total_cmp(&a.lost()).then(a.pc().total_cmp(&b.pc()))); }
fn lost_marks(a: &[&Row]) -> f64 { a.iter().map(|r| r.m - r.aw).sum() }
fn refs<S: AsRef<str>>(a: &[S]) -> String { a.iter().take(6).map(|x| x.as_ref()).collect::<Vec<_>>().join(", ") + if a.len() > 6 { "…" } else { "" } }
fn names(a: &[&Row]) -> String { refs(&a.iter().map(|r| r.name.as_str()).collect::<Vec<_>>()) }
/// "Quadratics 2.5"
fn place(r: &Row) -> String { if r.sec > 0 { format!("{} {}.{}", r.c.title(), r.c.n(), r.sec) } else { r.c.title() } }
fn section(h: String, items: Vec<String>) -> J { obj! { "h" => h, "items" => items } }

/// { lead, secs: [{h, items: [html]}], plan: [{text, act, arg, sec, label}] }
pub fn build(x: &J, a: &App, focus: &str) -> J {
    let all = rows(x); let at = x.get("at").n(); let past: Vec<&J> = a.s.get("exams").arr().iter().filter(|e| e.get("state").s() == "done" && e.get("id") != x.get("id") && e.get("at").n() < at).collect();
    let mut units = by_chapter(&all); lost_first(&mut units); let weak: HashSet<&str> = units.iter().filter(|u| u.lost() > 0.0 && u.pc() < 0.7).take(4).map(|u| u.c.id).collect();
    let keep = |c: &Ch| match focus { "AS" | "A2" => c.yr() == focus, "weak" => weak.contains(c.id), f if f.starts_with("u:") => c.id == &f[2..], _ => true };
    let rows: Vec<Row> = all.iter().filter(|r| keep(r.c)).cloned().collect(); let (mut secs, mut plan): (Vec<J>, Vec<J>) = (vec![], vec![]);
    if rows.is_empty() { return obj! { "lead" => if focus == "weak" { "No topic in this exam fell below 70%, so there is nothing to single out. Try the whole-exam view for the individual marks you dropped." } else { "This exam had no questions in that category." }, "secs" => secs, "plan" => plan }; }
    let mut us = by_chapter(&rows); lost_first(&mut us); let m: f64 = rows.iter().map(|r| r.m).sum(); let w: f64 = rows.iter().map(|r| r.aw).sum(); let lost = m - w; let tech = focus == "tech";

    // headline
    let top: Vec<&Unit> = us.iter().filter(|u| u.lost() > 0.0).take(2).collect(); let mut lead = format!("You scored {w} out of {m} ({}%){}. ", pct(w / m), if focus == "all" || tech { "" } else { " on the questions in this view" });
    lead += &match top.len() { 0 => "Nothing dropped at all.".into(), 1 => format!("{} {} on {}.", if lost == 1.0 { "The only mark lost".into() } else { format!("All {lost} lost marks") }, if lost == 1.0 { "was" } else { "were" }, top[0].c.title()), _ => format!("{} cost the most ({}), then {} ({}).", top[0].c.title(), plural(top[0].lost(), "mark"), top[1].c.title(), top[1].lost()) };
    let pc = |e: &J| pct(e.get("score").n() / e.get("marks").n()); let same = |k: &str, e: &J, d: &str| { let z = |j: &J| if j.get(k).s().is_empty() { d.to_string() } else { j.get(k).s().to_string() }; z(e) == z(x) };
    if focus == "all" { if let Some(p) = past.iter().filter(|e| same("kind", e, "") && same("lv", e, "") && same("diff", e, "std")).last() { let d = pc(x) - pc(p); lead += &if d > 2.0 { format!(" That is up {d} points on your last one like this.") } else if d < -2.0 { format!(" That is {} points below your last one like this; the sections below show why.", -d) } else { " That is level with your last one like this.".into() }; } }

    let pick = |f: &dyn Fn(&Row) -> bool| rows.iter().filter(|r| r.lost() && f(r)).collect::<Vec<&Row>>();
    let slips = pick(&|r| slip(&r.tag).is_some()); let blank = pick(&|r| r.tag == "blank"); let wrong = pick(&|r| r.tag == "misconception"); let mut meth = pick(&|r| r.tag == "method" || r.tag == "concept"); let own = pick(&|r| r.tag == "self");
    if !tech {
        let mut it = vec![]; let mut good: Vec<&Unit> = us.iter().filter(|u| u.pc() >= 0.8 && u.m >= 3.0).collect(); good.sort_by(|a, b| (b.m * b.pc()).total_cmp(&(a.m * a.pc()))); good.truncate(4);
        if !good.is_empty() { it.push(format!("Secure here: {}.", list(&good.iter().map(|u| format!("<b>{}</b> ({}/{})", u.c.title(), u.aw, u.m)).collect::<Vec<_>>()))); }
        for u in &us { let h = past.iter().map(|e| e.get("units").get(u.c.id)).filter(|e| !e.is_null()).fold((0.0, 0.0), |t, e| (t.0 + e.at(0).n(), t.1 + e.at(1).n())); if h.1 > 0.0 && u.m >= 3.0 && u.pc() - h.0 / h.1 >= 0.25 { it.push(format!("{} has improved: {}% across earlier exams, {}% now.", u.c.title(), pct(h.0 / h.1), pct(u.pc()))); } }
        let brave: Vec<&Row> = rows.iter().filter(|r| r.d >= 3 && !r.lost() && r.m >= 3.0).collect(); if !brave.is_empty() { it.push(format!("You got full marks on some of the hardest parts: {}.", names(&brave))); }
        it.truncate(5); if !it.is_empty() { secs.push(section("What went well".into(), it)); }
        if !wrong.is_empty() { secs.push(section(format!("Ideas to put right ({})", plural(lost_marks(&wrong), "mark")), wrong.iter().map(|r| format!("<b>{}</b>, {}: {}", r.name, place(r), rich(&r.msg))).collect())); }
        if !meth.is_empty() { let n = lost_marks(&meth); meth.sort_by(|a, b| (b.m - b.aw).total_cmp(&(a.m - a.aw))); secs.push(section(format!("Method gaps ({})", plural(n, "mark")), meth.iter().take(7).map(|r| format!("<b>{}</b>, {}: {}{}{}", r.name, place(r), if r.aw > 0.0 { "you had part of this. " } else { "" }, if r.ms[0].starts_with('M') { "The way in was: " } else { "The mark was for: " }, rich(view::strip_code(&r.ms[0])))).collect())); }
        if !own.is_empty() { secs.push(section(format!("Written reasoning ({})", plural(lost_marks(&own), "mark")), own.iter().take(5).map(|r| format!("<b>{}</b>, {}: you gave yourself {} of {}. Compare your wording with the mark scheme line by line: {}", r.name, place(r), r.aw, r.m, rich(view::strip_code(r.ms.last().unwrap())))).collect())); }
    }
    if !slips.is_empty() {
        let mut g: Vec<(&str, Vec<&Row>)> = vec![]; for r in &slips { match g.iter_mut().find(|e| e.0 == r.tag) { Some(e) => e.1.push(r), None => g.push((&r.tag, vec![r])) } } g.sort_by(|a, b| lost_marks(&b.1).total_cmp(&lost_marks(&a.1)));
        secs.push(section(format!("Slips ({})", plural(lost_marks(&slips), "mark")), g.iter().map(|(t, v)| { let s = slip(t).unwrap(); format!("<b>{}</b> in {}. {}{}", cap(s.1), names(v), if a.s.get("tags").get(t).n() - v.len() as f64 >= 3.0 { "This keeps coming up in your work, not just today. " } else { "" }, s.2) }).collect()));
    } else if tech { secs.push(section("Slips".into(), vec!["No sign, rounding, exact-form or missing-constant errors were detected. The marks you dropped were about method, not carelessness.".into()])); }

    // blanks and time
    let mut tm = vec![]; let (mins, left, over) = (x.get("mins").n(), x.get("left").n(), x.get("over").b()); let per = mins * 60.0 / x.get("marks").n(); let last = all.iter().filter(|r| !r.blank).map(|r| r.i as i64).max().unwrap_or(-1);
    if !blank.is_empty() {
        let (end, mid): (Vec<&Row>, Vec<&Row>) = blank.iter().partition(|r| r.i as i64 > last);
        if !end.is_empty() { tm.push(format!("{} went on parts at the end you did not reach ({}). {}", plural(lost_marks(&end), "mark"), names(&end), if left > 120.0 { format!("You still had {} minutes left, so it was not time that stopped you: write down a first line for each.", rnd(left / 60.0)) } else { "Pace is the fix: move on once a question has had its share of time and come back later.".into() })); }
        if !mid.is_empty() { tm.push(format!("{} went on parts you left blank along the way ({}). Even a correct formula or a diagram usually earns a method mark.", plural(lost_marks(&mid), "mark"), names(&mid))); }
    }
    let mut slow: Vec<(usize, f64, f64, f64)> = x.get("qs").arr().iter().enumerate().filter(|(_, r)| keep(chapter_of(r.get("tpl").s()))).map(|(i, r)| (i, r.get("t").n(), view::get(r.get("tpl").s(), r.get("seed").n()).marks(), r.get("aw").arr().iter().map(|v| v.n()).sum())).filter(|t: &(usize, f64, f64, f64)| t.1 > 150.0 && t.1 > 2.0 * per * t.2).collect(); slow.sort_by(|a, b| (b.1 / b.2).total_cmp(&(a.1 / a.2))); slow.truncate(3);
    if !slow.is_empty() { tm.push(format!("Slowest for their marks: {}. The target on this paper is about {} minutes a mark.", list(&slow.iter().map(|t| format!("<b>Q{}</b> ({} min for {}, {} earned)", t.0 + 1, rnd(t.1 / 60.0), plural(t.2, "mark"), t.3)).collect::<Vec<_>>()), fixed(per / 60.0, 1.0))); }
    if (focus == "all" || tech) && left > mins * 60.0 * 0.15 && lost > 0.0 && !over { let s = lost_marks(&slips); tm.push(format!("You finished with {} minutes spare. Use them to substitute answers back in: {}.", rnd(left / 60.0), if s > 1.0 { format!("that would have caught some of the {} lost to slips", plural(s, "mark")) } else { "start with the questions you found hardest".into() })); }
    if over { tm.push("The clock ran out on this one. Next time, check where you are at the halfway point and aim to have half the marks attempted.".into()); }
    if !tm.is_empty() { secs.push(section("Time and coverage".into(), tm)); } else if tech { secs.push(section("Time and coverage".into(), vec!["You attempted every part, and no question took much more than its share of the time.".into()])); }

    // plan
    let mut pri: Vec<(f64, &Unit)> = us.iter().filter(|u| u.lost() > 0.0).map(|u| (u.lost() * (0.6 + 0.2 * u.c.w) * (1.3 - a.mastery(u.c.id).unwrap_or(0.0) * 0.5), u)).collect(); pri.sort_by(|a, b| b.0.total_cmp(&a.0)); pri.truncate(3); let mut listed: Vec<&str> = vec![];
    for (_, u) in &pri {
        if let Some(p) = u.c.pre.iter().find(|p| a.mastery(p).map_or(false, |m| m < 0.45)) { if u.pc() < 0.5 && !listed.contains(p) { listed.push(p); plan.push(obj! { "text" => format!("<b>{}</b> first. {} relies on it, and your record there is shaky.", ch(p).title(), u.c.title()), "act" => "chapter", "arg" => *p, "sec" => 0.0, "label" => "Open chapter" }); } }
        if listed.contains(&u.c.id) { continue; } listed.push(u.c.id); let s: Vec<String> = u.secs.iter().take(3).map(|n| format!("{}.{n} {}", u.c.n(), u.c.secs[n - 1].0)).collect(); let one = u.secs.len() == 1;
        plan.push(obj! { "text" => format!("<b>{}</b>: {} ({} lost in {}).{}", u.c.title(), if u.pc() < 0.4 { "go back to the key facts and a worked example, then practise" } else { "do one practice set" }, plural(u.lost(), "mark"), refs(&u.refs), if s.is_empty() { String::new() } else { format!(" The marks went in {}.", list(&s)) }), "act" => if one { "practice" } else { "chapter" }, "arg" => u.c.id, "sec" => if one { u.secs[0] as f64 } else { 0.0 }, "label" => if one { "Practise that section" } else { "Open chapter" } });
    }
    plan.truncate(4);
    if !pri.is_empty() { let gain = rnd(pri.iter().map(|p| p.1.lost()).sum::<f64>() / 2.0); let np = 100.0 * (x.get("score").n() + gain) / x.get("marks").n(); plan.push(obj! { "text" => format!("Then sit a short mock on {}. Winning back half the marks lost there would take this paper to {}%, around grade {}.", list(&pri.iter().map(|p| p.1.c.title()).collect::<Vec<_>>()), rnd(np), grade_for(np, x.get("lv").s(), &words(x.get("mods")))), "act" => "target", "arg" => pri.iter().map(|p| p.1.c.id).collect::<Vec<_>>().join(","), "sec" => 0.0, "label" => "Set it up" }); }
    obj! { "lead" => lead, "secs" => secs, "plan" => plan }
}
