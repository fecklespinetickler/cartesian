//! Questions, solutions and working as ready-to-show HTML. The screens never see raw maths.
use crate::answer::{self, marks_for, Kind, Mark};
use crate::bank::{self, line_marks, Part, Q};
use crate::course::*;
use crate::json::J;
use crate::maths::esc;
use crate::mathml::{mathml, rich, try_mathml};

pub const LET: [&str; 8] = ["a", "b", "c", "d", "e", "f", "g", "h"];
pub fn strip_code(l: &str) -> &str { if line_marks(l) > 0.0 { l[2..].trim_start() } else { l } }
pub fn get(tpl: &str, seed: f64) -> Q { bank::make(bank::find(tpl).expect("question type"), seed as u32) }
pub fn strings(j: &J) -> Vec<String> { j.arr().iter().map(|a| a.s().to_string()).collect() }

fn placeholder(k: Kind) -> &'static str { match k { Kind::Num => "Type your answer", Kind::Expr => "Type an expression", Kind::Set => "All solutions, separated by commas", Kind::Pt => "In order, like (2, -3)", Kind::Mat => "Row by row, like 1, 2; 3, 4", Kind::Cx => "Like 3 + 2i", Kind::Vec => "Like 3i - 2j, or (3, -2)", Kind::Eqn => "Type an equation", Kind::Ineq => "Like x < 2 or x > 5", _ => "" } }
/// A question to answer. `ans` is whatever has been typed so far.
pub fn question(c: &Ch, tpl: &str, seed: f64, ans: &[String]) -> J {
    let q = get(tpl, seed); let many = q.parts.len() > 1; let (n, sec) = section_of(c, tpl);
    let parts: Vec<J> = q.parts.iter().enumerate().map(|(i, p)| {
        let v = ans.get(i).cloned().unwrap_or_default(); let kind = match p.a.kind { Kind::Mc => "mc", Kind::Written => "written", _ => "type" };
        obj! { "let" => if many { LET[i] } else { "" }, "q" => rich(&p.q), "m" => p.m, "kind" => kind, "ak" => format!("{:?}", p.a.kind), "size" => if p.a.kind == Kind::Mat { format!("{}x{}", p.a.rows(), p.a.cols) } else { String::new() }, "vs" => p.a.vars.clone(), "opts" => p.a.opts.iter().map(|o| rich(o)).collect::<Vec<_>>(), "pre" => if p.a.pre_tex().is_empty() { String::new() } else { mathml(p.a.pre_tex()) }, "unit" => p.a.unit.clone(), "hint" => placeholder(p.a.kind), "pv" => if kind == "type" { preview(p, &v) } else { String::new() }, "v" => v }
    }).collect();
    obj! { "tpl" => tpl, "seed" => seed, "topic" => c.title(), "sec" => if n > 0 { format!("{}.{n} {sec}", c.n()) } else { String::new() }, "m" => q.marks(), "stem" => rich(&q.q), "parts" => parts }
}
/// Live preview of a typed answer.
pub fn preview(p: &Part, v: &str) -> String { match answer::preview(&p.a, v) { Ok(t) if t.is_empty() => String::new(), Ok(t) => try_mathml(&t, false).unwrap_or_default(), Err(e) => format!("<span class=\"soft\">{}</span>", esc(&e)) } }
pub fn scheme(p: &Part) -> Vec<J> { p.ms.iter().map(|l| obj! { "c" => &l[..2], "n" => line_marks(l), "h" => rich(strip_code(l)) }).collect() }
pub fn model(p: &Part) -> String { match p.a.kind { Kind::Written => String::new(), Kind::Mc => format!("<b>{}</b> {}", ["A", "B", "C", "D", "E"][p.a.right], rich(&p.a.opts[p.a.right])), _ => mathml(&p.a.tex()) } }
/// How a part was marked, with its mark scheme.
pub fn solution(p: &Part, r: &Mark, aw: f64) -> J {
    let k = if aw >= p.m { "good" } else if aw > 0.0 { "some" } else { "bad" }; let word = if k == "good" { "Correct" } else if k == "some" { "Partly right" } else if r.tag == "blank" { "Blank" } else { "Not right" };
    obj! { "k" => k, "word" => if p.written() { "" } else { word }, "got" => aw, "m" => p.m, "msg" => if r.tag == "self" { String::new() } else { rich(&r.msg) }, "model" => model(p), "ms" => scheme(p), "written" => p.written() }
}
pub fn mark_all(q: &Q, ans: &[String]) -> Vec<Mark> { q.parts.iter().enumerate().map(|(i, p)| answer::mark_for(&p.a, ans.get(i).map_or("", |s| s), &p.traps, &p.q)).collect() }
pub fn award(q: &Q, res: &[Mark]) -> Vec<f64> { res.iter().zip(&q.parts).map(|(r, p)| marks_for(r, p.m)).collect() }

/// Typed working: lines that read as maths are set as maths, the rest stay as words.
pub fn working(text: &str) -> String {
    text.lines().map(|l| match answer::working_tex(l).and_then(|t| try_mathml(&t, false).ok()) { Some(m) => format!("<div class=\"wl\">{m}</div>"), None => format!("<div class=\"wl words\">{}</div>", if l.trim().is_empty() { "&nbsp;".into() } else { esc(l) }) }).collect()
}
/// Every line of a full solution, for a worked example.
pub fn steps(q: &Q) -> Vec<J> {
    let many = q.parts.len() > 1; let mut o = vec![];
    for (i, p) in q.parts.iter().enumerate() { for (n, l) in p.ms.iter().enumerate() { o.push(obj! { "let" => if many && n == 0 { LET[i] } else { "" }, "h" => rich(strip_code(l)), "ans" => if n + 1 == p.ms.len() { model(p) } else { String::new() } }); } } o
}
