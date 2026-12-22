//! The question bank. Each template is a function from random numbers to a question with its
//! mark scheme; mark-scheme lines start M, A or B and the number of marks, as Edexcel's do.
pub use crate::answer::*;
pub use crate::dia;
pub use crate::dia::Curve;
pub use crate::expr::{fn_of, texOf};
pub use crate::maths::*;
pub use crate::answer::num as ans;
pub use crate::maths::pw as power;
pub use crate::{cells, col, ms, traps, vals};
pub use macros::t;
pub use std::f64::consts::{FRAC_PI_2, PI};

/// The modules for one edition, and every question type in them.
macro_rules! banks { ($($m:ident),*) => { $(mod $m;)* pub fn all() -> impl Iterator<Item = &'static T> { [$($m::LIST),*].into_iter().flatten() } } }
#[cfg(not(feature = "fm"))]
banks!(pure1, pure2, extra, applied, y1pure, y1app, y2pure, y2app, more1, more2, more3, more4, more5, death, hades);
#[cfg(feature = "fm")]
banks!(fm_core1, fm_core2, fm_pure, fm_stats, fm_mech, fm_dec, fm_more1, fm_more2, fm_death, fm_hades);
/// The questions kept for Death and Hades, rated 4 and 5, with the chapter each one ends in. They are in no section.
pub fn deep() -> impl Iterator<Item = &'static (&'static str, &'static str)> { #[cfg(not(feature = "fm"))] let v = [death::HOME, hades::HOME]; #[cfg(feature = "fm")] let v = [fm_death::HOME, fm_hades::HOME]; v.into_iter().flatten() }

/// Gravity, as the exam paper tells you to take it.
pub const G: f64 = 9.8;

/// A function chosen at random along with its description.
pub type Fx = std::rc::Rc<dyn Fn(f64) -> f64>;
pub fn fx(f: impl Fn(f64) -> f64 + 'static) -> Fx { std::rc::Rc::new(f) }
/// sin, cos, tan, sec, cosec, cot or their inverses, by name.
pub fn trig(f: &str, x: f64) -> f64 { fn_of(format!("{f}(x)"))(x) }
/// Simple LaTeX such as `x^2\sin 3x` or `xe^{2x}` as typed text.
pub fn plain(s: &str) -> String { let mut s = s.replace(r"\ln x", "ln(x)"); for k in 1..10 { for f in ["sin", "cos", "tan"] { s = s.replace(&format!("\\{f} {k}x"), &format!("{f}({k}x)")); } s = s.replace(&format!("e^{{{k}x}}"), &format!("*e^({k}x)")); } s }

/// Traps given as pairs of typed text: wrong answer, message.
pub fn traps_of(w: Vec<Vec<String>>) -> Traps { w.into_iter().map(|p| (Val::S(p[0].clone()), p[1].clone())).collect() }
pub fn val(s: &str) -> f64 { crate::expr::val_str(s) }

#[derive(Clone, Debug)]
pub struct Part { pub q: String, pub a: Ans, pub ms: Vec<String>, pub m: f64, pub traps: Traps }
#[derive(Clone, Debug)]
pub struct Q { pub q: String, pub parts: Vec<Part>, /** independent check that the answer is right */ pub v: bool }
impl Q { pub fn retry() -> Q { Q { q: String::new(), parts: vec![], v: true } } pub fn marks(&self) -> f64 { self.parts.iter().map(|p| p.m).sum() } }
/// id, difficulty 1 to 3 (4 for Death mode, 5 for Hades), 'c' core skill or 'e' exam question, generator
pub struct T(pub &'static str, pub u8, pub char, pub fn(&mut Rng) -> Q);

/// Marks on one mark-scheme line.
pub fn line_marks(l: &str) -> f64 { let b = l.as_bytes(); if b.len() > 1 && b"MAB".contains(&b[0]) && b[1].is_ascii_digit() { (b[1] - b'0') as f64 } else { 0.0 } }
#[allow(non_snake_case)]
pub fn P(q: String, a: Ans, ms: Vec<String>) -> Part { let m = ms.iter().map(|l| line_marks(l)).sum(); Part { q, a, ms, m, traps: vec![] } }
impl Part { pub fn traps(mut self, t: Traps) -> Part { self.traps = t; self } }
/// Shorter ways to write questions.
pub fn p_(q: impl Into<String>, a: Ans, ms: Vec<String>) -> Part { P(q.into(), a, ms) }
pub fn qs(q: impl Into<String>, parts: Vec<Part>, v: bool) -> Q { Q { q: q.into(), parts, v } }
pub fn one(q: impl Into<String>, a: Ans, ms: Vec<String>, v: bool) -> Q { qs(q, vec![p_("", a, ms)], v) }
impl Q {
    /// Common wrong answers for a one-part question.
    pub fn slip(mut self, t: Traps) -> Q { self.parts[0].traps = t; self }
    /// How to type the answer to a one-part question.
    pub fn ask(mut self, s: &str) -> Q { self.parts[0].q = s.into(); self }
    /// Ask for new numbers unless the condition holds.
    pub fn keep(self, ok: bool) -> Q { if ok { self } else { Q::retry() } }
}
pub fn ms_of<S: AsRef<str>>(a: &[S]) -> Vec<String> { a.iter().map(|x| x.as_ref().to_string()).collect() }
#[macro_export]
macro_rules! ms { ($($x:expr),* $(,)?) => { vec![$({ let s: String = $x.into(); s }),*] } }
#[macro_export]
macro_rules! traps { ($(($w:expr, $m:expr)),* $(,)?) => { vec![$(($crate::answer::Val::from($w), { let s: String = $m.into(); s })),*] } }
#[macro_export]
macro_rules! cells { ($($x:expr),* $(,)?) => { vec![$({ let mut s = String::new(); $crate::maths::Put::put(&$x, &mut s); s }),*] } }

pub fn find(id: &str) -> Option<&'static T> { all().find(|t| t.0 == id) }

/// Build a question from its template and seed. A generator may ask for new numbers.
pub fn make(t: &T, seed: u32) -> Q {
    for i in 0..400u32 { let q = (t.3)(&mut Rng::new(seed.wrapping_add(i.wrapping_mul(7919)))); if !q.parts.is_empty() { return tidy(q); } }
    panic!("no valid question for {}", t.0)
}
/// Generated coefficients of one: -1x^2 reads as -x^2. Only touches text inside maths.
fn tidy(mut q: Q) -> Q {
    q.q = ones(&q.q);
    for p in &mut q.parts { p.q = ones(&p.q); for l in &mut p.ms { *l = ones(l); } p.a.tidy(|s| { let t = ones(&format!("${s}$")); t[1..t.len() - 1].to_string() }, ones); }
    q
}
fn ones(s: &str) -> String {
    if !s.contains('1') { return s.into(); }
    let (mut o, mut r) = (String::with_capacity(s.len()), s);
    while let Some(a) = r.find('$') {
        match r[a + 1..].find('$') {
            Some(0) => { o.push_str(&r[..a + 1]); r = &r[a + 1..]; }
            Some(n) => {
                o.push_str(&r[..a + 1]); let c: Vec<char> = r[a + 1..a + 1 + n].chars().collect();
                for (i, &x) in c.iter().enumerate() {
                    let before = i == 0 || !(c[i - 1].is_ascii_alphanumeric() || ".}_^\\".contains(c[i - 1]));
                    let after = matches!(c.get(i + 1), Some('x' | 't')) && !c.get(i + 2).map_or(false, |y| y.is_ascii_alphabetic());
                    if !(x == '1' && before && after) { o.push(x); }
                }
                o.push('$'); r = &r[a + 2 + n..];
            }
            None => break,
        }
    }
    o + r
}
