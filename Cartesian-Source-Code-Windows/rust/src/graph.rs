//! The grapher. It has its own reader, because graphs need more than answers do: functions and letters
//! the student defines, points, lists, piecewise rules, restrictions, derivatives, integrals and fits.
//! The screen sends every line with the window being looked at; curves come back as paths in pixels.
use crate::calc::{fmt_num, neat};
use crate::json::J;
use crate::mathml::mathml;
use crate::maths::*;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::f64::consts::PI;
use std::fmt::Write;
use std::rc::Rc;

type Res<T> = Result<T, String>;
fn no<T>(s: impl Into<String>) -> Res<T> { Err(s.into()) }

// ---------------------------------------------------------------- reading
#[derive(Clone, Debug, PartialEq)]
enum Tok { N(f64), Id(String), Fn(&'static str), D(String), Op(char) }
/// Functions that may be written without brackets, and their other spellings. asin is a times sin here.
const LOOSE: [(&str, &str); 28] = [("arcsinh", "arcsinh"), ("arccosh", "arccosh"), ("arctanh", "arctanh"), ("arcsin", "arcsin"), ("arccos", "arccos"), ("arctan", "arctan"), ("cosec", "cosec"), ("floor", "floor"), ("sinh", "sinh"), ("cosh", "cosh"), ("tanh", "tanh"), ("sech", "sech"), ("csch", "cosech"), ("coth", "coth"), ("sqrt", "sqrt"), ("cbrt", "cbrt"), ("ceil", "ceil"), ("sin", "sin"), ("cos", "cos"), ("tan", "tan"), ("sec", "sec"), ("csc", "cosec"), ("cot", "cot"), ("log", "log"), ("exp", "exp"), ("abs", "abs"), ("sgn", "sign"), ("ln", "ln")];
/// Functions that are only functions in front of a bracket, so that their letters can still be multiplied.
const WORDS: [&str; 30] = ["normalpdf", "normalcdf", "binompdf", "binomcdf", "distance", "midpoint", "nthroot", "polygon", "stdevp", "length", "median", "round", "stdev", "total", "count", "mean", "sign", "sort", "prod", "min", "max", "mod", "gcd", "lcm", "var", "int", "sum", "nCr", "nPr", "hcf"];

/// d/dx or d^2/dx^2: the letter, how many times, and how long the sign is.
fn ddx(s: &[char]) -> Option<(char, usize, usize)> { let is = |a: usize, t: &str| t.chars().enumerate().all(|(i, c)| s.get(a + i) == Some(&c)); let v = |i: usize| s.get(i).copied().filter(|c| c.is_alphabetic()); if is(0, "d^2/d") && is(6, "^2") { v(5).map(|c| (c, 2, 8)) } else if is(0, "d/d") { v(3).map(|c| (c, 1, 4)) } else { None } }
fn tokens(src: &str) -> Res<Vec<Tok>> {
    let mut s = String::new();
    for c in src.chars() { match c { '−' | '–' | '—' => s.push('-'), '×' | '·' | '∙' | '⋅' => s.push('*'), '÷' => s.push('/'), '√' => s.push_str("sqrt"), '²' => s.push_str("^2"), '³' => s.push_str("^3"), '′' | '’' => s.push('\''), '½' => s.push_str("(1/2)"), c => s.push(c) } }
    let s: Vec<char> = s.replace("<=", "≤").replace(">=", "≥").replace("...", "…").replace("theta", "θ").chars().collect(); let (mut t, mut i) = (vec![], 0); let digit = |i: usize| s.get(i).map_or(false, |c: &char| c.is_ascii_digit());
    while i < s.len() {
        let c = s[i]; if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_digit() || (c == '.' && digit(i + 1)) { let st = i; while digit(i) { i += 1; } if s.get(i) == Some(&'.') && (digit(i + 1) || i == st) { i += 1; while digit(i) { i += 1; } } t.push(Tok::N(s[st..i].iter().collect::<String>().parse().unwrap_or(f64::NAN))); continue; }
        if let Some((v, n, k)) = ddx(&s[i..]) { for _ in 0..n { t.push(Tok::D(v.to_string())); } i += k; continue; }
        if c.is_alphabetic() {
            let rest: String = s[i..s.len().min(i + 10)].iter().collect();
            let hit = LOOSE.iter().find(|n| rest.starts_with(n.0)).map(|n| (n.0.len(), n.1)).or_else(|| WORDS.iter().find(|n| rest.starts_with(**n) && s[i + n.len()..].iter().find(|c| !c.is_whitespace()) == Some(&'(')).map(|n| (n.len(), *n)));
            if let Some((n, f)) = hit { t.push(Tok::Fn(f)); i += n; continue; }
            if rest.starts_with("pi") { t.push(Tok::Id("π".into())); i += 2; continue; } i += 1; let mut n = c.to_string();
            if s.get(i) == Some(&'_') { i += 1; n.push('_'); if matches!(s.get(i), Some('(' | '{')) { i += 1; while i < s.len() && s[i] != ')' && s[i] != '}' { if s[i].is_alphanumeric() { n.push(s[i]); } i += 1; } i += 1; } else if digit(i) { while digit(i) { n.push(s[i]); i += 1; } } else if let Some(x) = s.get(i).filter(|x| x.is_alphabetic()) { n.push(*x); i += 1; } if n.ends_with('_') { return no("Fill in the small letter or number"); } }
            t.push(Tok::Id(n)); continue;
        }
        if c == '∞' { t.push(Tok::N(f64::INFINITY)); i += 1; continue; }
        if "+-*/^()|!,=~<>≤≥[]{}:.'…_".contains(c) { t.push(Tok::Op(c)); i += 1; continue; } return no(format!("“{c}” is not something this can read"));
    } Ok(t)
}

#[derive(Clone, Debug)]
enum A { N(f64), V(String), Neg(Box<A>), Op(char, Box<A>, Box<A>), Fn(&'static str, Vec<A>), Call(String, usize, Vec<A>), Pair(Vec<A>), List(Vec<A>), Range(Vec<A>, Box<A>), At(Box<A>, Box<A>), Piece(Vec<(Cmp, A)>, Option<Box<A>>), Dot(Box<A>, bool), D(String, Box<A>), Big(u8, String, Box<[A; 3]>) }
#[derive(Clone, Debug)]
struct Cmp { a: Vec<A>, o: Vec<char> }
fn bx<T>(a: T) -> Box<T> { Box::new(a) }
const RELS: &str = "=<>≤≥";

struct P<'a> { t: Vec<Tok>, p: usize, abs: usize, fns: &'a HashSet<String> }
impl P<'_> {
    fn op(&self, c: char) -> bool { self.t.get(self.p) == Some(&Tok::Op(c)) }
    fn take(&mut self, c: char) -> bool { let y = self.op(c); if y { self.p += 1; } y }
    fn eat(&mut self, c: char) -> Res<()> { if self.take(c) { Ok(()) } else { no(match c { ')' => "Close the bracket", ']' => "Close the list with ]", '}' => "Close the condition with }", _ => "Something is missing" }) } }
    fn rel(&mut self) -> Option<char> { match self.t.get(self.p) { Some(Tok::Op(c)) if RELS.contains(*c) || *c == '~' => { let c = *c; self.p += 1; Some(c) } _ => None } }
    fn starts(&self) -> bool { match self.t.get(self.p) { Some(Tok::Op('(' | '{' | '[')) => true, Some(Tok::Op('|')) => self.abs == 0, Some(Tok::Op(_)) | None => false, _ => true } }
    fn sum(&mut self) -> Res<A> { let mut a = self.term()?; loop { let c = if self.take('+') { '+' } else if self.take('-') { '-' } else { return Ok(a) }; a = A::Op(c, bx(a), bx(self.term()?)); } }
    fn term(&mut self) -> Res<A> { let mut a = self.unary()?; loop { a = if self.take('*') { A::Op('*', bx(a), bx(self.unary()?)) } else if self.take('/') { A::Op('/', bx(a), bx(self.unary()?)) } else if self.starts() { A::Op('*', bx(a), bx(self.power()?)) } else { return Ok(a) }; } }
    fn unary(&mut self) -> Res<A> { if self.take('-') { Ok(A::Neg(bx(self.unary()?))) } else if self.take('+') { self.unary() } else { self.power() } }
    fn power(&mut self) -> Res<A> { let b = self.postfix()?; if self.take('^') { Ok(A::Op('^', bx(b), bx(self.expo()?))) } else { Ok(b) } }
    fn expo(&mut self) -> Res<A> { if self.take('-') { Ok(A::Neg(bx(self.expo()?))) } else { self.power() } }
    fn postfix(&mut self) -> Res<A> {
        let mut a = self.atom()?; loop {
            if self.take('!') { a = A::Fn("fact", vec![a]); } else if self.take('[') { a = A::At(bx(a), bx(self.list()?)); }
            else if self.op('.') { self.p += 1; match self.t.get(self.p) { Some(Tok::Id(v)) if v == "x" || v == "y" => { a = A::Dot(bx(a), v == "x"); self.p += 1; } _ => return no("After a dot, use x or y, as in P.x") } } else { return Ok(a); }
        }
    }
    /// What a function written without brackets acts on.
    fn arg(&mut self, tight: bool) -> Res<A> {
        if self.take('(') { let a = self.sum()?; self.eat(')')?; return Ok(a); } if tight { return self.power(); } if self.take('-') { return Ok(A::Neg(bx(self.arg(false)?))); } if !self.starts() { return no("A function needs something to act on"); }
        let mut a = self.power()?; while self.starts() && !self.op('(') && !self.op('{') && !matches!(self.t[self.p], Tok::Fn(_)) { a = A::Op('*', bx(a), bx(self.power()?)); } Ok(a)
    }
    fn args(&mut self) -> Res<Vec<A>> { self.eat('(')?; let mut v = vec![self.sum()?]; while self.take(',') { v.push(self.sum()?); } self.eat(')')?; Ok(v) }
    fn list(&mut self) -> Res<A> {
        if self.take(']') { return Ok(A::List(vec![])); } let mut v = vec![self.sum()?];
        loop { if self.take('…') { self.take(','); let b = self.sum()?; self.eat(']')?; return Ok(A::Range(v, bx(b))); } if self.take(',') { if !self.op('…') { v.push(self.sum()?); } continue; } self.eat(']')?; return Ok(A::List(v)); }
    }
    fn piece(&mut self) -> Res<A> {
        let mut v = vec![]; loop {
            let a = self.sum()?; let mut c = Cmp { a: vec![a], o: vec![] }; while let Some(o) = self.rel() { c.o.push(o); c.a.push(self.sum()?); }
            if c.o.is_empty() { self.eat('}')?; return if v.is_empty() { no("A condition needs =, < or >, as in {x > 0}") } else { Ok(A::Piece(v, c.a.pop().map(bx))) }; }
            let x = if self.take(':') { self.sum()? } else { A::N(1.0) }; v.push((c, x)); if self.take(',') { continue; } self.eat('}')?; return Ok(A::Piece(v, None));
        }
    }
    fn atom(&mut self) -> Res<A> {
        let k = match self.t.get(self.p) { Some(k) => k.clone(), None => return no("This is not finished yet") }; self.p += 1;
        match k {
            Tok::N(v) => Ok(A::N(v)), Tok::D(v) => { let b = if self.op('(') { self.postfix()? } else { self.arg(false)? }; Ok(A::D(v, bx(b))) }
            Tok::Id(n) if self.fns.contains(&n) => { let mut d = 0; while self.take('\'') { d += 1; } if !self.op('(') { return no(format!("Write {n} with a bracket: {n}(x)")); } Ok(A::Call(n, d, self.args()?)) }
            Tok::Id(n) => Ok(A::V(n)),
            Tok::Op('(') => { let a = self.sum()?; if self.op(',') { let mut v = vec![a]; while self.take(',') { v.push(self.sum()?); } self.eat(')')?; return Ok(A::Pair(v)); } self.eat(')')?; Ok(a) }
            Tok::Op('|') => { self.abs += 1; let a = self.sum()?; if !self.take('|') { return no("Close the modulus with |"); } self.abs -= 1; Ok(A::Fn("abs", vec![a])) }
            Tok::Op('[') => self.list(), Tok::Op('{') => self.piece(),
            Tok::Fn(f @ ("int" | "sum" | "prod")) => {
                self.eat('(')?; let b = self.sum()?; if self.take(')') && f == "sum" { return Ok(A::Fn("total", vec![b])); } let gap = || String::from(if f == "int" { "Fill in the limits of the integral" } else { "Fill in where the sum starts and ends" }); self.eat(',').map_err(|_| gap())?; let v = match self.t.get(self.p) { Some(Tok::Id(v)) => v.clone(), _ => return no("Say which letter changes, as in int(x^2, x, 0, 3)") }; self.p += 1;
                self.eat(',').map_err(|_| gap())?; let lo = self.sum().map_err(|_| gap())?; self.eat(',').map_err(|_| gap())?; let hi = self.sum().map_err(|_| gap())?; self.eat(')')?; Ok(A::Big(match f { "int" => 0, "sum" => 1, _ => 2 }, v, bx([b, lo, hi])))
            }
            Tok::Fn(f) if WORDS.contains(&f) => Ok(A::Fn(f, self.args()?)),
            Tok::Fn(f) => {
                if f == "log" && self.take('_') { let b = if self.take('(') { let b = self.sum()?; self.eat(')')?; b } else { self.atom()? }; return Ok(A::Fn("logb", vec![self.arg(false)?, b])); }
                if self.take('^') {
                    let e = self.expo()?; if let A::Neg(x) = &e { if matches!(**x, A::N(v) if v == 1.0) { let g = match f { "sin" => "arcsin", "cos" => "arccos", "tan" => "arctan", "sinh" => "arcsinh", "cosh" => "arccosh", "tanh" => "arctanh", _ => "" }; if !g.is_empty() { return Ok(A::Fn(g, vec![self.arg(false)?])); } } }
                    return Ok(A::Op('^', bx(A::Fn(f, vec![self.arg(false)?])), bx(e)));
                } Ok(A::Fn(f, vec![self.arg(f == "sqrt" || f == "cbrt")?]))
            }
            Tok::Op(c) => no(match c { '=' | '<' | '>' | '≤' | '≥' | '~' => "Something is missing next to the sign".to_string(), _ => format!("“{c}” does not fit here") }),
        }
    }
}
/// One line: expressions joined by = < > or ~.
fn line(s: &str, fns: &HashSet<String>) -> Res<Cmp> {
    let t = tokens(s)?; let mut p = P { t, p: 0, abs: 0, fns }; let mut c = Cmp { a: vec![p.sum()?], o: vec![] };
    loop { if let Some(o) = p.rel() { c.o.push(o); c.a.push(p.sum()?); } else if p.take(',') { let mut v = vec![c.a.pop().unwrap(), p.sum()?]; while p.take(',') { v.push(p.sum()?); } c.a.push(A::List(v)); } else { return match p.t.get(p.p) { None => Ok(c), Some(Tok::Op(')')) => no("There is an extra closing bracket"), _ => no("This does not read as maths yet") }; } }
}
/// f(x, y) = ... names a function, unless the letter is x or y.
fn heading(s: &str) -> Option<String> {
    let t = tokens(s).ok()?; let Some(Tok::Id(n)) = t.first() else { return None }; if n == "x" || n == "y" || t.get(1) != Some(&Tok::Op('(')) { return None; }
    let mut i = 2; loop { if !matches!(t.get(i), Some(Tok::Id(_))) { return None; } match t.get(i + 1) { Some(Tok::Op(',')) => i += 2, Some(Tok::Op(')')) => return if t.get(i + 2) == Some(&Tok::Op('=')) { Some(n.clone()) } else { None }, _ => return None } }
}
impl A {
    fn each(&self, f: &mut dyn FnMut(&A)) { match self { A::N(_) | A::V(_) => {} A::Neg(a) | A::Dot(a, _) | A::D(_, a) => f(a), A::Op(_, a, b) | A::At(a, b) => { f(a); f(b); } A::Fn(_, v) | A::Call(_, _, v) | A::Pair(v) | A::List(v) => v.iter().for_each(f), A::Range(v, b) => { v.iter().for_each(&mut *f); f(b); } A::Piece(v, e) => { for (c, x) in v { c.a.iter().for_each(&mut *f); f(x); } if let Some(e) = e { f(e); } } A::Big(_, _, v) => v.iter().for_each(f) } }
    fn names(&self, o: &mut BTreeSet<String>) { if let A::V(n) = self { o.insert(n.clone()); } self.each(&mut |a| a.names(o)); }
    /// A plain number, as on a slider.
    fn plain(&self) -> Option<f64> { match self { A::N(v) => Some(*v), A::Neg(a) => a.plain().map(|v| -v), _ => None } }
}

// ---------------------------------------------------------------- working out
type Fp = fn(&[f64]) -> f64;
#[derive(Clone)]
enum X { N(f64), L(Rc<Vec<f64>>), S(usize), Neg(Box<X>), Op(char, Box<X>, Box<X>), F(fn(f64) -> f64, u8, Box<X>), M(Fp, Vec<X>), Agg(&'static str, Vec<X>), Ls(Vec<X>), At(Box<X>, Box<X>), Pc(Vec<(Cx, X)>, Option<Box<X>>), Let(usize, Box<X>, Box<X>), D(usize, usize, Box<X>, Box<X>), Big(u8, usize, Box<[X; 3]>) }
#[derive(Clone)]
struct Cx { a: Vec<X>, o: Vec<char>, y: bool }
/// A number (or list of them), a point (or list of them), or a shape.
#[derive(Clone)]
enum V { S(X), P(X, X), Poly(Vec<(X, X)>) }
struct E { s: Vec<f64>, ix: usize, deg: bool, loose: bool, fine: bool }
impl E { fn new(n: usize, deg: bool) -> E { E { s: vec![f64::NAN; n + 4], ix: 0, deg, loose: false, fine: false } } }

fn one(n: &str) -> Option<(fn(f64) -> f64, u8)> {
    Some(match n { "sin" => (f64::sin, 1), "cos" => (f64::cos, 1), "tan" => (f64::tan, 1), "sec" => (|x| 1.0 / x.cos(), 1), "cosec" => (|x| 1.0 / x.sin(), 1), "cot" => (|x| 1.0 / x.tan(), 1), "arcsin" => (f64::asin, 2), "arccos" => (f64::acos, 2), "arctan" => (f64::atan, 2), "sinh" => (f64::sinh, 0), "cosh" => (f64::cosh, 0), "tanh" => (f64::tanh, 0), "sech" => (|x| 1.0 / x.cosh(), 0), "cosech" => (|x| 1.0 / x.sinh(), 0), "coth" => (|x| 1.0 / x.tanh(), 0), "arcsinh" => (f64::asinh, 0), "arccosh" => (f64::acosh, 0), "arctanh" => (f64::atanh, 0), "ln" => (f64::ln, 0), "log" => (f64::log10, 0), "exp" => (f64::exp, 0), "sqrt" => (f64::sqrt, 0), "cbrt" => (f64::cbrt, 0), "abs" => (f64::abs, 0), "floor" => (f64::floor, 0), "ceil" => (f64::ceil, 0), "round" => (rnd, 0), "sign" => (sgn, 0), "fact" => (factorial, 0), _ => return None })
}
fn many(n: &str) -> Option<(Fp, usize)> {
    Some(match n { "mod" => (|v| v[0] - v[1] * (v[0] / v[1]).floor(), 2), "nCr" => (|v| nCr(v[0], v[1]), 2), "nPr" => (|v| nCr(v[0], v[1]) * factorial(v[1]), 2), "logb" => (|v| v[0].ln() / v[1].ln(), 2), "nthroot" => (|v| power(v[0], 1.0 / v[1]), 2), "normalpdf" => (|v| (-((v[0] - v[1]) / v[2]).powi(2) / 2.0).exp() / (v[2] * (2.0 * PI).sqrt()), 3), "normalcdf" => (|v| normCdf(v[1].min(1e12), v[2], v[3]) - normCdf(v[0].max(-1e12), v[2], v[3]), 4), "binompdf" => (|v| if is_int(v[2]) { binPdf(v[0], v[1], v[2]) } else { f64::NAN }, 3), "binomcdf" => (|v| binCdf(v[0].min(1e4), v[1], v[2].floor()), 3), _ => return None })
}
/// Real powers, allowing odd roots of negatives when the power is a fraction.
fn power(b: f64, e: f64) -> f64 {
    if b < 0.0 && !is_int(e) { for d in [3.0, 5.0, 7.0, 9.0] { let n: f64 = e * d; if (n - rnd(n)).abs() < 1e-9 { return if rnd(n) % 2.0 != 0.0 { -1.0 } else { 1.0 } * (-b).powf(e); } } return f64::NAN; } b.powf(e)
}
const GL: [(f64, f64); 5] = [(0.0, 0.5688888888888889), (0.5384693101056831, 0.47862867049936647), (-0.5384693101056831, 0.47862867049936647), (0.906179845938664, 0.23692688505618908), (-0.906179845938664, 0.23692688505618908)];
impl X {
    fn each<'a>(&'a self, f: &mut dyn FnMut(&'a X)) { match self { X::N(_) | X::L(_) | X::S(_) => {} X::Neg(a) | X::F(_, _, a) => f(a), X::Op(_, a, b) | X::At(a, b) | X::Let(_, a, b) | X::D(_, _, a, b) => { f(a); f(b); } X::M(_, v) | X::Agg(_, v) | X::Ls(v) => v.iter().for_each(f), X::Pc(v, e) => { for (_, x) in v { f(x); } if let Some(e) = e { f(e); } } X::Big(_, _, v) => v.iter().for_each(f) } }
    /// Does it depend on this letter? `conds`: count the conditions in curly brackets too.
    fn uses(&self, s: usize, conds: bool) -> bool { if let X::S(k) = self { return *k == s; } if let (X::Pc(v, _), true) = (self, conds) { if v.iter().any(|c| c.0.a.iter().any(|x| x.uses(s, true))) { return true; } } let mut y = false; self.each(&mut |x| y = y || x.uses(s, conds)); y }
    /// How many values it has, if it is a list.
    fn len(&self) -> Option<usize> {
        match self { X::L(v) => Some(v.len()), X::Ls(v) => Some(v.len()), X::Agg("sort", v) => v[0].len(), X::Agg(..) => None, X::At(_, i) => i.len(), _ => { let mut n: Option<usize> = None; let mut f = |k: Option<usize>| if let Some(k) = k { n = Some(n.map_or(k, |n| n.min(k))); }; self.each(&mut |x| f(x.len())); if let X::Pc(v, _) = self { for c in v { for x in &c.0.a { f(x.len()); } } } n } }
    }
    fn all(&self, e: &mut E) -> Vec<f64> { let n = self.len().unwrap_or(1); let was = e.ix; let v = (0..n).map(|i| { e.ix = i; self.ev(e) }).collect(); e.ix = was; v }
    fn ev(&self, e: &mut E) -> f64 {
        match self {
            X::N(v) => *v, X::S(i) => e.s[*i], X::L(v) => v.get(e.ix).copied().unwrap_or(f64::NAN), X::Ls(v) => v.get(e.ix).map_or(f64::NAN, |x| x.ev(e)), X::Neg(a) => -a.ev(e),
            X::Op(o, a, b) => { let (a, b) = (a.ev(e), b.ev(e)); match o { '+' => a + b, '-' => a - b, '*' => a * b, '/' => a / b, _ => power(a, b) } }
            X::F(f, k, a) => { let a = a.ev(e); if e.deg && *k == 1 { let v = f(a * PI / 180.0); if v.abs() < 1e-15 { 0.0 } else if v.abs() > 1e15 { f64::NAN } else { v } } else if e.deg && *k == 2 { f(a) * 180.0 / PI } else { f(a) } }
            X::M(f, v) => { let mut a = [0.0; 4]; for (i, x) in v.iter().enumerate() { a[i] = x.ev(e); } f(&a[..v.len()]) }
            X::Agg(k, v) => {
                let mut a: Vec<f64> = vec![]; for x in v { a.extend(x.all(e)); } let n = a.len() as f64; let mean = a.iter().sum::<f64>() / n; let ss = |d: f64| a.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / d;
                match *k { "total" => a.iter().sum(), "mean" => mean, "length" | "count" => n, "min" => a.iter().copied().fold(f64::INFINITY, |m, x| if x < m { x } else { m }), "max" => a.iter().copied().fold(f64::NEG_INFINITY, |m, x| if x > m { x } else { m }), "median" => { a.sort_by(f64::total_cmp); if a.is_empty() { f64::NAN } else { (a[(a.len() - 1) / 2] + a[a.len() / 2]) / 2.0 } } "sort" => { a.sort_by(f64::total_cmp); a.get(e.ix).copied().unwrap_or(f64::NAN) } "var" => ss(n - 1.0), "stdev" => ss(n - 1.0).sqrt(), "stdevp" => ss(n).sqrt(), "lcm" => a.iter().copied().fold(1.0, |m, x| (m * x / gcd(m, x)).abs()), _ => a.iter().copied().fold(0.0, gcd) }
            }
            X::At(l, i) => { let k = rnd(i.ev(e)); if !(k >= 1.0 && k < 1e7) { return f64::NAN; } let was = e.ix; e.ix = k as usize - 1; let v = l.ev(e); e.ix = was; v }
            X::Pc(v, d) => { for (c, x) in v { if c.holds(e) { return x.ev(e); } } d.as_ref().map_or(f64::NAN, |x| x.ev(e)) }
            X::Let(s, a, b) => { let v = a.ev(e); e.s[*s] = v; b.ev(e) }
            X::D(s, n, b, at) => { let x = at.ev(e); slope(b, *s, x, *n, e) }
            X::Big(k, s, v) => {
                let (lo, hi) = (v[1].ev(e), v[2].ev(e)); if lo.is_nan() || hi.is_nan() { return f64::NAN; }
                if *k > 0 { let (a, b) = (rnd(lo), rnd(hi)); if b - a > 20000.0 { return f64::NAN; } let mut o = if *k == 1 { 0.0 } else { 1.0 }; let mut i = a; while i <= b { e.s[*s] = i; let x = v[0].ev(e); if *k == 1 { o += x } else { o *= x } i += 1.0; } return o; }
                if hi < lo { return -X::area(&v[0], *s, hi, lo, e); } X::area(&v[0], *s, lo, hi, e)
            }
        }
    }
    fn area(f: &X, s: usize, a: f64, b: f64, e: &mut E) -> f64 {
        if a == b { return 0.0; } let (ia, ib) = (a.is_infinite(), b.is_infinite()); let (u, w) = match (ia, ib) { (false, false) => (a, b), (true, true) => (-1.0, 1.0), _ => (0.0, 1.0) }; let n = if e.fine { 800 } else { 30 }; let h = (w - u) / n as f64; let mut o = 0.0;
        for i in 0..n { let m = u + (i as f64 + 0.5) * h; for (z, k) in GL { let t = m + z * h / 2.0; let (x, d) = match (ia, ib) { (false, false) => (t, 1.0), (true, true) => (t / (1.0 - t * t), (1.0 + t * t) / (1.0 - t * t).powi(2)), (false, true) => (a + t / (1.0 - t), 1.0 / (1.0 - t).powi(2)), _ => (b - t / (1.0 - t), 1.0 / (1.0 - t).powi(2)) }; e.s[s] = x; o += k * f.ev(e) * d; } } o * h / 2.0
    }
}
impl Cx { fn holds(&self, e: &mut E) -> bool { if self.y && e.loose { return true; } let mut a = self.a[0].ev(e); for (i, o) in self.o.iter().enumerate() { let b = self.a[i + 1].ev(e); if !match o { '<' => a < b, '>' => a > b, '≤' => a <= b, '≥' => a >= b, _ => (a - b).abs() <= 1e-9 * (1.0 + b.abs()) } { return false; } a = b; } true } }
fn slope(b: &X, s: usize, x: f64, n: usize, e: &mut E) -> f64 {
    if n == 0 { e.s[s] = x; return b.ev(e); } let big = x.abs().max(1.0); let mut at = |d: f64, n: usize| slope(b, s, x + d, n, e);
    match n { 1 => { let h = 1e-4 * big; (8.0 * (at(h, 0) - at(-h, 0)) - (at(2.0 * h, 0) - at(-2.0 * h, 0))) / (12.0 * h) } 2 => { let h = 2e-3 * big; (-at(2.0 * h, 0) + 16.0 * at(h, 0) - 30.0 * at(0.0, 0) + 16.0 * at(-h, 0) - at(-2.0 * h, 0)) / (12.0 * h * h) } _ => { let h = 2e-2 * big; (at(h, n - 1) - at(-h, n - 1)) / (2.0 * h) } }
}

// ---------------------------------------------------------------- letters and functions the student defines
#[derive(Clone)]
enum Def { Num(A), Fun(Vec<String>, A), Val(V) }
type Sc = Vec<(String, V)>;
struct C { defs: HashMap<String, Def>, done: HashMap<String, V>, stack: Vec<String>, next: usize, size: usize, miss: BTreeSet<String>, deg: bool }
const PTS: &str = "Points can be added, subtracted, or multiplied by a number";
impl C {
    fn slot(&mut self) -> usize { self.next += 1; self.next - 1 }
    fn env(&self) -> E { E::new(self.next, self.deg) }
    fn num(&mut self, a: &A, sc: &Sc) -> Res<X> { match self.c(a, sc)? { V::S(x) => Ok(x), _ => no("That needs a number, not a point") } }
    fn konst(&mut self, a: &A, sc: &Sc) -> Res<f64> { let x = self.num(a, sc)?; if (0..self.next).any(|s| s < 4 && x.uses(s, true)) { return no("This has to be a number"); } let mut e = self.env(); e.fine = true; Ok(x.ev(&mut e)) }
    /// The value of a letter defined on another line, worked out once.
    fn letter(&mut self, n: &str, a: &A) -> Res<V> {
        if let Some(v) = self.done.get(n) { return Ok(v.clone()); } if self.stack.iter().any(|s| s == n) { return no(format!("{n} is defined using itself")); } self.stack.push(n.into()); let r = self.c(a, &vec![]); self.stack.pop(); let v = r?; let mut e = self.env(); e.fine = true;
        let mut f = |x: &X| if x.len().is_some() { X::L(Rc::new(x.all(&mut e))) } else { X::N(x.ev(&mut e)) }; let v = match &v { V::S(x) => V::S(f(x)), V::P(x, y) => V::P(f(x), f(y)), V::Poly(p) => V::Poly(p.iter().map(|q| (f(&q.0), f(&q.1))).collect()) }; self.done.insert(n.into(), v.clone()); Ok(v)
    }
    fn c(&mut self, a: &A, sc: &Sc) -> Res<V> {
        self.size += 1; if self.size > 40000 { return no("That is too long to draw"); } let s = |x: X| Ok(V::S(x));
        match a {
            A::N(v) => s(X::N(*v)),
            A::V(n) => { if let Some(v) = sc.iter().rev().find(|v| v.0 == *n) { return Ok(v.1.clone()); } match n.as_str() { "e" => return s(X::N(std::f64::consts::E)), "π" => return s(X::N(PI)), _ => {} } match self.defs.get(n).cloned() { Some(Def::Num(a)) => self.letter(n, &a), Some(Def::Val(v)) => Ok(v), Some(Def::Fun(..)) => no(format!("Write {n} with a bracket: {n}(x)")), None => { self.miss.insert(n.clone()); s(X::N(1.0)) } } }
            A::Neg(a) => Ok(match self.c(a, sc)? { V::S(X::N(v)) => V::S(X::N(-v)), V::S(x) => V::S(X::Neg(bx(x))), V::P(x, y) => V::P(X::Neg(bx(x)), X::Neg(bx(y))), _ => return no(PTS) }),
            A::Op(o, a, b) => { let op = |a: &X, b: &X| X::Op(*o, bx(a.clone()), bx(b.clone())); Ok(match (self.c(a, sc)?, self.c(b, sc)?) { (V::S(a), V::S(b)) => V::S(X::Op(*o, bx(a), bx(b))), (V::P(a, b), V::P(c, d)) if *o == '+' || *o == '-' => V::P(op(&a, &c), op(&b, &d)), (V::S(k), V::P(a, b)) if *o == '*' => V::P(op(&k, &a), op(&k, &b)), (V::P(a, b), V::S(k)) if *o == '*' || *o == '/' => V::P(op(&a, &k), op(&b, &k)), _ => return no(PTS) }) }
            A::Pair(v) => if v.len() == 2 { Ok(V::P(self.num(&v[0], sc)?, self.num(&v[1], sc)?)) } else { no("A point has two coordinates, as in (2, 3)") },
            A::List(v) => {
                let (mut xs, mut ys) = (vec![], vec![]); for a in v { match self.c(a, sc)? { V::S(x) if ys.is_empty() => xs.push(x), V::P(x, y) if ys.len() == xs.len() => { xs.push(x); ys.push(y); } _ => return no("A list holds numbers or points, not both") } } if xs.iter().any(|x| x.len().is_some()) { return no("A list cannot go inside another list"); }
                let l = |v: Vec<X>| if v.iter().all(|x| matches!(x, X::N(_))) { X::L(Rc::new(v.iter().map(|x| if let X::N(v) = x { *v } else { 0.0 }).collect())) } else { X::Ls(v) }; Ok(if ys.is_empty() { V::S(l(xs)) } else { V::P(l(xs), l(ys)) })
            }
            A::Range(v, b) => { let k: Vec<f64> = v.iter().map(|a| self.konst(a, sc)).collect::<Res<_>>()?; let (a, b) = (k[0], self.konst(b, sc)?); let d = if k.len() > 1 { k[k.len() - 1] - k[k.len() - 2] } else if b < a { -1.0 } else { 1.0 }; let n = ((b - a) / d + 1e-9).floor() + 1.0; if !(n <= 10000.0) { return no("That list is too long"); } s(X::L(Rc::new((0..n.max(0.0) as usize).map(|i| a + d * i as f64).collect()))) }
            A::At(a, i) => {
                let v = self.c(a, sc)?; let list = match &v { V::S(x) => x.len().is_some(), V::P(x, y) => x.len().or(y.len()).is_some(), _ => false }; if !list { return self.c(&A::Op('*', a.clone(), i.clone()), sc); }
                let i = match &**i { A::List(v) if v.len() == 1 => self.num(&v[0], sc)?, i => self.num(i, sc)? }; let at = |l: X| X::At(bx(l), bx(i.clone())); Ok(match v { V::S(x) => V::S(at(x)), V::P(x, y) => V::P(at(x), at(y)), v => v })
            }
            A::Piece(v, d) => { let mut o = vec![]; for (c, x) in v { let a: Vec<X> = c.a.iter().map(|a| self.num(a, sc)).collect::<Res<_>>()?; let y = a.iter().any(|x| x.uses(1, true)); o.push((Cx { a, o: c.o.clone(), y }, self.num(x, sc)?)); } let d = match d { Some(d) => Some(bx(self.num(d, sc)?)), None => None }; s(X::Pc(o, d)) }
            A::Dot(a, x) => match self.c(a, sc)? { V::P(a, b) => s(if *x { a } else { b }), _ => no("Only a point has .x and .y") },
            A::D(v, b) => { let k = self.slot(); let mut sc2 = sc.clone(); sc2.push((v.clone(), V::S(X::S(k)))); let b = self.num(b, &sc2)?; let at = self.num(&A::V(v.clone()), sc)?; s(X::D(k, 1, bx(b), bx(at))) }
            A::Big(k, v, b) => { let i = self.slot(); let mut sc2 = sc.clone(); sc2.push((v.clone(), V::S(X::S(i)))); s(X::Big(*k, i, bx([self.num(&b[0], &sc2)?, self.num(&b[1], sc)?, self.num(&b[2], sc)?]))) }
            A::Call(n, d, v) => {
                let Some(Def::Fun(ps, body)) = self.defs.get(n).cloned() else { return no(format!("{n} is not a function")) }; if ps.len() != v.len() { return no(format!("{n} takes {} value{}", ps.len(), if ps.len() == 1 { "" } else { "s" })); } if *d > 0 && ps.len() > 1 { return no("Only a function of one letter can be differentiated this way"); } let me = format!("{n}()"); if self.stack.contains(&me) { return no(format!("{n} is defined using itself")); }
                if *d > 0 { let at = self.num(&v[0], sc)?; let k = self.slot(); self.stack.push(me); let b = self.num(&body, &vec![(ps[0].clone(), V::S(X::S(k)))]); self.stack.pop(); return s(X::D(k, *d, bx(b?), bx(at))); }
                let (mut inner, mut lets) = (vec![], vec![]); for (p, a) in ps.iter().zip(v) { let x = self.c(a, sc)?; match x { V::S(x) if !matches!(x, X::N(_) | X::S(_)) && x.len().is_none() => { let k = self.slot(); lets.push((k, x)); inner.push((p.clone(), V::S(X::S(k)))); } x => inner.push((p.clone(), x)) } }
                self.stack.push(me); let r = self.c(&body, &inner); self.stack.pop(); let wrap = |mut x: X| { for (k, v) in &lets { if x.uses(*k, true) { x = X::Let(*k, bx(v.clone()), bx(x)); } } x }; Ok(match r? { V::S(x) => V::S(wrap(x)), V::P(x, y) => V::P(wrap(x), wrap(y)), V::Poly(p) => V::Poly(p.into_iter().map(|q| (wrap(q.0), wrap(q.1))).collect()) })
            }
            A::Fn(f, v) => {
                if let "polygon" | "distance" | "midpoint" = *f {
                    let mut p = vec![]; for a in v { match self.c(a, sc)? { V::P(x, y) => match x.len().or(y.len()) { Some(n) => for i in 1..=n { let at = |l: &X| X::At(bx(l.clone()), bx(X::N(i as f64))); p.push((at(&x), at(&y))); }, None => p.push((x, y)) }, _ => return no(format!("{f} needs points, as in {f}((0,0),(3,4))")) } }
                    if *f == "polygon" { return if p.len() < 2 || p.len() > 500 { no("A polygon needs its corners") } else { Ok(V::Poly(p)) }; } if p.len() != 2 { return no(format!("{f} needs two points")); } let op = |o: char, a: X, b: X| X::Op(o, bx(a), bx(b)); let (b, a) = (p.pop().unwrap(), p.pop().unwrap());
                    return Ok(if *f == "midpoint" { let m = |a, b| op('/', op('+', a, b), X::N(2.0)); V::P(m(a.0, b.0), m(a.1, b.1)) } else { let q = |a, b| op('^', op('-', a, b), X::N(2.0)); V::S(X::F(f64::sqrt, 0, bx(op('+', q(a.0, b.0), q(a.1, b.1))))) });
                }
                let x: Vec<X> = v.iter().map(|a| self.num(a, sc)).collect::<Res<_>>()?; if let Some((g, k)) = one(f) { if x.len() != 1 { return no(format!("{f} takes one value")); } return s(X::F(g, k, bx(x.into_iter().next().unwrap()))); }
                if let Some((g, n)) = many(f) { if x.len() != n { return no(match *f { "normalpdf" => "Use normalpdf(x, μ, σ)".into(), "normalcdf" => "Use normalcdf(a, b, μ, σ)".into(), "binompdf" | "binomcdf" => format!("Use {f}(n, p, x)"), _ => format!("{f} takes {n} values") }); } return s(X::M(g, x)); } s(X::Agg(f, x))
            }
        }
    }
    /// Fit the letters nobody has defined, by least squares. Returns them with R².
    fn fit(&mut self, l: &A, r: &A) -> Res<(Vec<(String, f64)>, f64)> {
        let y = self.num(l, &vec![])?; if y.len().is_none() { return no("The left side of ~ has to be a list, such as y_1 from a table"); } self.num(r, &vec![])?; let ps: Vec<String> = std::mem::take(&mut self.miss).into_iter().collect(); if ps.is_empty() { return no("Use letters for the numbers to find, as in y_1 ~ mx_1 + c"); } if ps.len() > 8 { return no("That is too many letters to find at once"); }
        let k: Vec<usize> = ps.iter().map(|_| self.slot()).collect(); let sc: Sc = ps.iter().zip(&k).map(|(p, k)| (p.clone(), V::S(X::S(*k)))).collect(); let f = self.num(r, &sc)?; let mut e = self.env(); let y = y.all(&mut e); if f.len().is_none() { return no("The right side of ~ needs a list too, such as x_1"); }
        let mut at = |p: &[f64]| -> Vec<f64> { for (i, v) in k.iter().zip(p) { e.s[*i] = *v; } f.all(&mut e) }; let keep: Vec<usize> = { let v = at(&vec![1.0; ps.len()]); (0..y.len().min(v.len())).filter(|i| y[*i].is_finite()).collect() }; if keep.len() < 2 { return no("There are not enough points yet"); } let ss = |v: &[f64]| keep.iter().map(|i| (y[*i] - v[*i]).powi(2)).sum::<f64>(); let n = ps.len(); let mut best = (f64::INFINITY, vec![1.0; n]);
        for st in [1.0, 0.1, -1.0, 5.0, 0.5] {
            let mut p = vec![st; n]; let mut v = at(&p); let mut s = ss(&v); let mut lam = 1e-3; if !s.is_finite() { continue; }
            for _ in 0..300 {
                let j: Vec<Vec<f64>> = (0..n).map(|i| { let h = 1e-6 * p[i].abs().max(1e-3); let (mut a, mut b) = (p.clone(), p.clone()); a[i] += h; b[i] -= h; let (a, b) = (at(&a), at(&b)); keep.iter().map(|q| (a[*q] - b[*q]) / (2.0 * h)).collect() }).collect(); let d: Vec<f64> = keep.iter().map(|i| y[*i] - v[*i]).collect(); let mut moved = false;
                for _ in 0..12 { let mut m: Vec<Vec<f64>> = (0..n).map(|a| { let mut r: Vec<f64> = (0..n).map(|b| dot(&j[a], &j[b]) * if a == b { 1.0 + lam } else { 1.0 } + if a == b { 1e-15 } else { 0.0 }).collect(); r.push(dot(&j[a], &d)); r }).collect(); let q: Vec<f64> = match solve(&mut m) { Some(x) => p.iter().zip(x).map(|(p, x)| p + x).collect(), None => { lam *= 10.0; continue; } }; let w = at(&q); let t = ss(&w); if t.is_finite() && t <= s { moved = s - t > 1e-14 * s.max(1e-300); p = q; v = w; s = t; lam = (lam * 0.2).max(1e-12); break; } lam *= 5.0; } if !moved { break; }
            } if s < best.0 * (1.0 - 1e-9) { best = (s, p); } if best.0 < 1e-18 { break; }
        }
        if !best.0.is_finite() { return no("No fit could be found"); } let m = keep.iter().map(|i| y[*i]).sum::<f64>() / keep.len() as f64; let t = keep.iter().map(|i| (y[*i] - m).powi(2)).sum::<f64>(); Ok((ps.into_iter().zip(best.1.iter().map(|v| if (v - rnd(*v)).abs() < 1e-9 { rnd(*v) } else { *v })).collect(), if t > 0.0 { 1.0 - best.0 / t } else { 1.0 }))
    }
}
fn solve(m: &mut [Vec<f64>]) -> Option<Vec<f64>> { let n = m.len(); for i in 0..n { let k = (i..n).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?; m.swap(i, k); if !(m[i][i].abs() > 1e-300) { return None; } for r in 0..n { if r != i { let f = m[r][i] / m[i][i]; for c in i..=n { m[r][c] -= f * m[i][c]; } } } } Some((0..n).map(|i| m[i][n] / m[i][i]).collect()) }

// ---------------------------------------------------------------- drawing
#[derive(Clone, Copy)]
struct Win { x: f64, y: f64, kx: f64, ky: f64, w: f64, h: f64 }
type Pt = (f64, f64);
impl Win { fn px(&self, x: f64, y: f64) -> Pt { (self.w / 2.0 + (x - self.x) * self.kx, self.h / 2.0 - (y - self.y) * self.ky) } fn inv(&self, a: f64, b: f64) -> Pt { (self.x + (a - self.w / 2.0) / self.kx, self.y - (b - self.h / 2.0) / self.ky) } }
fn ok(p: Pt) -> bool { p.0.is_finite() && p.1.is_finite() }
/// Draws straight pieces, cutting each at the edge of the window so that steep lines keep their slope.
struct Pen { o: String, on: bool, w: f64, h: f64 }
impl Pen {
    fn new(w: &Win) -> Pen { Pen { o: String::new(), on: false, w: w.w, h: w.h } }
    fn to(&mut self, a: Pt, b: Pt) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1); let (mut t0, mut t1) = (0.0f64, 1.0f64); for (p, q) in [(-dx, a.0 + 60.0), (dx, self.w + 60.0 - a.0), (-dy, a.1 + 60.0), (dy, self.h + 60.0 - a.1)] { if p == 0.0 { if q < 0.0 { self.on = false; return; } } else if p < 0.0 { t0 = t0.max(q / p); } else { t1 = t1.min(q / p); } } if t0 > t1 { self.on = false; return; }
        if !self.on || t0 > 0.0 { let _ = write!(self.o, "M{:.2} {:.2}", a.0 + t0 * dx, a.1 + t0 * dy); } let _ = write!(self.o, "L{:.2} {:.2}", a.0 + t1 * dx, a.1 + t1 * dy); self.on = t1 >= 1.0;
    }
    /// Join two places on a curve, adding more between them wherever it bends, and leaving gaps where it breaks.
    fn seg(&mut self, f: &mut dyn FnMut(f64) -> Pt, a: f64, pa: Pt, b: f64, pb: Pt, deep: u32, first: f64) {
        let m = (a + b) / 2.0; match (ok(pa), ok(pb)) {
            (false, false) => { self.on = false; if deep < 2 { let pm = f(m); if ok(pm) { self.seg(f, a, pa, m, pm, deep + 1, first); self.seg(f, m, pm, b, pb, deep + 1, first); } } }
            (true, true) => {
                let d = (pb.0 - pa.0).hypot(pb.1 - pa.1); if deep > 13 { if d > 2.0 && d > first * 0.3 { self.on = false; } else { self.to(pa, pb); } return; } let pm = f(m); if !ok(pm) { self.seg(f, a, pa, m, pm, deep + 1, first); self.seg(f, m, pm, b, pb, deep + 1, first); return; }
                let off = |g: fn(Pt) -> f64, hi: f64| { let v = [g(pa), g(pm), g(pb)]; v.iter().all(|x| *x < -80.0) || v.iter().all(|x| *x > hi + 80.0) }; let far = off(|p| p.0, self.w) || off(|p| p.1, self.h); let bend = (pm.0 - (pa.0 + pb.0) / 2.0).hypot(pm.1 - (pa.1 + pb.1) / 2.0);
                if bend > 0.1 && !far { let first = first.max(d); self.seg(f, a, pa, m, pm, deep + 1, first); self.seg(f, m, pm, b, pb, deep + 1, first); } else { self.to(pa, pb); }
            }
            (left, _) => { let (mut g, mut pg, mut z) = if left { (a, pa, b) } else { (b, pb, a) }; for _ in 0..44 { let m = (g + z) / 2.0; let pm = f(m); if ok(pm) { g = m; pg = pm; } else { z = m; } } if left { self.seg(f, a, pa, g, pg, deep + 3, first); self.on = false; } else { self.on = false; self.seg(f, g, pg, b, pb, deep + 3, first); } }
        }
    }
    fn curve(&mut self, f: &mut dyn FnMut(f64) -> Pt, a: f64, b: f64, n: usize) { self.on = false; let mut last = (a, f(a)); for i in 1..=n { let u = a + (b - a) * i as f64 / n as f64; let p = f(u); self.seg(f, last.0, last.1, u, p, 0, 0.0); last = (u, p); } }
}
/// The line where f = 0, joined up, and the region where f > 0 if `fill`.
fn contour(w: &Win, f: &mut dyn FnMut(f64, f64) -> f64, fill: bool) -> (String, String) {
    let s = 4.0; let (nx, ny) = ((w.w / s).ceil() as usize + 1, (w.h / s).ceil() as usize + 1); let n = nx * ny; let mut at = |i: f64, j: f64| { let p = w.inv(i * s, j * s); f(p.0, p.1) }; let g: Vec<f64> = (0..n).map(|k| at((k % nx) as f64, (k / nx) as f64)).collect(); let up = |v: f64| v > 0.0;
    // where each edge is crossed: along (first n), then down
    let mut cut = vec![f64::NAN; 2 * n]; let mut rim = if fill { vec![f64::NAN; 2 * n] } else { vec![] };
    for k in 0..n { let (i, j) = ((k % nx) as f64, (k / nx) as f64); for (e, q, di, dj) in [(k, k + 1, 1.0, 0.0), (n + k, k + nx, 0.0, 1.0)] {
        if (di > 0.0 && k % nx + 1 == nx) || q >= n { continue; } let (a, b) = (g[k], g[q]); if up(a) == up(b) { continue; } let real = a.is_finite() && b.is_finite(); if !real && !fill { continue; }
        let (mut lo, mut hi, mut va, mut vb) = (0.0, 1.0, a, b); for _ in 0..11 { let m = (lo + hi) / 2.0; let v = at(i + di * m, j + dj * m); if up(v) == up(a) { lo = m; va = v; } else { hi = m; vb = v; } } let t = (lo + hi) / 2.0;
        if fill { rim[e] = t; } if real && va.is_finite() && vb.is_finite() && va.abs().max(vb.abs()) <= 0.5 * a.abs().max(b.abs()) { cut[e] = t; }
    } }
    let place = |e: usize, t: f64| { let k = e % n; let (i, j) = ((k % nx) as f64, (k / nx) as f64); if e < n { ((i + t) * s, j * s) } else { (i * s, (j + t) * s) } }; const NO: u32 = u32::MAX; let mut next = vec![[NO; 2]; 2 * n]; let mut join = |a: usize, b: usize| for (a, b) in [(a, b), (b, a)] { let q = &mut next[a]; if q[0] == NO { q[0] = b as u32 } else { q[1] = b as u32 } };
    for j in 0..ny - 1 { for i in 0..nx - 1 { let k = j * nx + i; let es = [k, n + k + 1, k + nx, n + k]; let c: Vec<usize> = es.iter().copied().filter(|e| cut[*e].is_finite()).collect(); if c.len() == 2 { join(c[0], c[1]); } else if c.len() == 4 { let m = at(i as f64 + 0.5, j as f64 + 0.5); if up(m) == up(g[k]) { join(c[0], c[1]); join(c[2], c[3]); } else { join(c[0], c[3]); join(c[1], c[2]); } } } }
    let mut o = String::new(); let mut seen = vec![false; 2 * n]; for ends in [true, false] { for st in 0..2 * n { if seen[st] || next[st][0] == NO || (ends && next[st][1] != NO) { continue; } let mut e = st; let mut m = 'M'; loop { seen[e] = true; let p = place(e, cut[e]); let _ = write!(o, "{m}{:.1} {:.1}", p.0, p.1); m = 'L'; match next[e].iter().find(|q| **q != NO && !seen[**q as usize]) { Some(q) => e = *q as usize, None => { if !ends && next[e].contains(&(st as u32)) { o.push('Z'); } break; } } } } }
    let mut r = String::new(); if fill { for j in 0..ny - 1 { let mut run: Option<usize> = None; for i in 0..nx { let k = j * nx + i; let full = i + 1 < nx && up(g[k]) && up(g[k + 1]) && up(g[k + nx]) && up(g[k + nx + 1]); if full { run.get_or_insert(i); continue; } if let Some(a) = run.take() { let _ = write!(r, "M{} {}h{}v4h-{}Z", a * 4, j * 4, (i - a) * 4, (i - a) * 4); } if i + 1 == nx { continue; }
        let (x, y) = (i as f64 * s, j as f64 * s); let cs = [(k, x, y, k), (k + 1, x + s, y, n + k + 1), (k + nx + 1, x + s, y + s, k + nx), (k + nx, x, y + s, n + k)]; let mut m = 'M'; for (q, a, b, e) in cs { if up(g[q]) { let _ = write!(r, "{m}{a} {b}"); m = 'L'; } if rim[e].is_finite() { let p = place(e, rim[e]); let _ = write!(r, "{m}{:.1} {:.1}", p.0, p.1); m = 'L'; } } if m == 'L' { r.push('Z'); } } } } (o, r)
}

// ---------------------------------------------------------------- places worth knowing
enum Cv { Y(X), X(X), I(X) }
impl Cv { /** zero on the curve */ fn f(&self, e: &mut E, x: f64, y: f64) -> f64 { e.s[0] = x; e.s[1] = y; match self { Cv::Y(f) => y - y_of(f, e, x), Cv::X(f) => x - f.ev(e), Cv::I(f) => f.ev(e) } } }
/// The height of y = f(x), leaving a gap where a condition on y fails.
fn y_of(f: &X, e: &mut E, x: f64) -> f64 { e.s[0] = x; e.loose = true; let y = f.ev(e); e.loose = false; if !y.is_finite() { return f64::NAN; } e.s[1] = y; f.ev(e) }
/// Where two curves are both zero, found from a coarse grid and then closed in on.
fn meet(w: &Win, f: &mut dyn FnMut(f64, f64) -> f64, g: &mut dyn FnMut(f64, f64) -> f64) -> Vec<Pt> {
    let s = 9.0; let (nx, ny) = ((w.w / s) as usize + 2, (w.h / s) as usize + 2); let grid = |f: &mut dyn FnMut(f64, f64) -> f64| -> Vec<f64> { (0..nx * ny).map(|k| { let p = w.inv((k % nx) as f64 * s - 0.37, (k / nx) as f64 * s - 0.53); f(p.0, p.1) }).collect() }; let (a, b) = (grid(f), grid(g)); let mixed = |v: &[f64], k: usize| { let c = [v[k], v[k + 1], v[k + nx], v[k + nx + 1]]; c.iter().all(|x| x.is_finite()) && c.iter().any(|x| *x > 0.0) && c.iter().any(|x| *x <= 0.0) }; let mut o: Vec<Pt> = vec![];
    for j in 0..ny - 1 { for i in 0..nx - 1 { let k = j * nx + i; if o.len() > 40 || !mixed(&a, k) || !mixed(&b, k) { continue; } let c = ((i as f64 + 0.5) * s, (j as f64 + 0.5) * s); let mut p = c; let h = 0.01; let mut done = false;
        for _ in 0..25 { let mut v = |p: Pt| { let q = w.inv(p.0, p.1); (f(q.0, q.1), g(q.0, q.1)) }; let (z, x1, x2, y1, y2) = (v(p), v((p.0 + h, p.1)), v((p.0 - h, p.1)), v((p.0, p.1 + h)), v((p.0, p.1 - h))); let (fx, gx, fy, gy) = ((x1.0 - x2.0) / (2.0 * h), (x1.1 - x2.1) / (2.0 * h), (y1.0 - y2.0) / (2.0 * h), (y1.1 - y2.1) / (2.0 * h)); let d = fx * gy - fy * gx; let (dx, dy) = ((z.0 * gy - z.1 * fy) / d, (fx * z.1 - gx * z.0) / d); if !dx.is_finite() || !dy.is_finite() { break; } p = (p.0 - dx, p.1 - dy); if (p.0 - c.0).hypot(p.1 - c.1) > 26.0 { break; } if dx.hypot(dy) < 1e-7 { done = true; break; } }
        if done && !o.iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) < 3.0) { o.push(p); } } } o.into_iter().map(|p| w.inv(p.0, p.1)).collect()
}
fn digits(k: f64) -> f64 { (k.log10() + 1.0).ceil().clamp(0.0, 9.0) }
fn spot(w: &Win, x: f64, y: f64) -> String { let z = |v: f64, k: f64| { let t = neat(v, digits(k)); if t == "−0" { "0".into() } else { t } }; format!("({}, {})", z(x, w.kx), z(y, w.ky)) }
fn keys(w: &Win, me: usize, all: &[(usize, Cv)], e: &mut E) -> Vec<J> {
    let Some((_, c)) = all.iter().find(|c| c.0 == me) else { return vec![] }; let ((x0, y1), (x1, y0)) = (w.inv(0.0, 0.0), w.inv(w.w, w.h)); let mut o: Vec<(f64, f64, &str)> = vec![];
    let mut add = |x: f64, y: f64, n: &'static str| { let z = |v: f64, k: f64| { let r = rnd(v * 1e6) / 1e6; if (v - r).abs() * k < 1e-5 { r } else { v } }; let (x, y) = (z(x, w.kx), z(y, w.ky)); if ok((x, y)) && y.abs() < 1e7 && o.len() < 80 && !o.iter().any(|p| (p.0 - x).abs() * w.kx < 2.0 && (p.1 - y).abs() * w.ky < 2.0) { o.push((x, y, n)); } };
    match c {
        Cv::Y(f) => { let c = std::cell::RefCell::new(&mut *e); let f1 = |x: f64| y_of(f, &mut c.borrow_mut(), x); for (_, g) in all.iter().filter(|c| c.0 != me) { if matches!(g, Cv::I(_)) { continue; } for x in roots_n(|x| { let y = f1(x); g.f(&mut c.borrow_mut(), x, y) }, x0, x1, 1500.0).into_iter().take(20) { add(x, f1(x), "Intersection"); } } let h = (x1 - x0) * 1e-5; for x in roots_n(|x| f1(x + h) - f1(x - h), x0, x1, 1500.0).into_iter().take(20) { let (a, m, b) = (f1(x - 40.0 * h), f1(x), f1(x + 40.0 * h)); if a > m && b > m { add(x, m, "Minimum"); } else if a < m && b < m { add(x, m, "Maximum"); } else if (a - m) * (b - m) < 0.0 && m.abs() < 1e6 && (a - b).abs() * w.ky < 1.0 { add(x, m, "Point of inflection"); } } for x in roots_n(&f1, x0, x1, 1500.0).into_iter().take(20) { if f1(x).abs() * w.ky < 0.5 { add(x, 0.0, "Root"); } } add(0.0, f1(0.0), "y-intercept"); }
        _ => { let c2 = std::cell::RefCell::new(&mut *e); let f1 = |x: f64, y: f64| c.f(&mut c2.borrow_mut(), x, y); for x in roots_n(|x| f1(x, 0.0), x0, x1, 1500.0).into_iter().take(20) { add(x, 0.0, "x-intercept"); } for y in roots_n(|y| f1(0.0, y), y0, y1, 1500.0).into_iter().take(20) { add(0.0, y, "y-intercept"); } let (hx, hy) = (0.02 / w.kx, 0.02 / w.ky); if !matches!(c, Cv::X(_)) { for p in meet(w, &mut |x, y| f1(x, y), &mut |x, y| f1(x + hx, y) - f1(x - hx, y)) { add(p.0, p.1, "Horizontal tangent"); } } for p in meet(w, &mut |x, y| f1(x, y), &mut |x, y| f1(x, y + hy) - f1(x, y - hy)) { add(p.0, p.1, "Vertical tangent"); } }
    }
    for (_, g) in all.iter().filter(|x| x.0 != me) { if matches!((c, g), (Cv::Y(_), Cv::Y(_) | Cv::X(_))) { continue; } let c2 = std::cell::RefCell::new(&mut *e); for p in meet(w, &mut |x, y| c.f(&mut c2.borrow_mut(), x, y), &mut |x, y| g.f(&mut c2.borrow_mut(), x, y)) { add(p.0, p.1, "Intersection"); } }
    o.iter().map(|p| obj! { "x" => p.0, "y" => p.1, "k" => p.2, "t" => spot(w, p.0, p.1) }).collect()
}
/// A value that is really a fraction or a multiple of π, written that way.
fn exact(v: f64) -> Option<String> {
    let frac = |v: f64, top: f64| { let (mut h, mut k, mut h0, mut k0, mut x) = (v.floor(), 1.0, 1.0, 0.0, v); for _ in 0..20 { if (h / k - v).abs() < 1e-11 * v.abs().max(1.0) { return Some((h, k)); } let f = x - x.floor(); if f < 1e-12 { break; } x = 1.0 / f; let a = x.floor(); (h, h0) = (a * h + h0, h); (k, k0) = (a * k + k0, k); if k > top { break; } } None }; if !v.is_finite() || v == 0.0 || v.abs() > 1e6 { return None; }
    if let Some((n, d)) = frac(v, 999.0) { return if d > 1.0 { Some(mathml(&fr(n, d))) } else { None }; } if let Some((n, d)) = frac(v / PI, 24.0) { return Some(mathml(&pit(n, d))); } if let Some((n, d)) = frac(v * v, 99.0) { if d == 1.0 && n < 10000.0 { return Some(mathml(&format!("{}{}", if v < 0.0 { "-" } else { "" }, surdTex(n)))); } } None
}
fn show(v: f64) -> String { fmt_num(prec_num(v, 9.0)) }
/// Is this coordinate something a drag can change: a number, or a letter with a slider?
fn handle(a: &A, c: &C) -> J { if a.plain().is_some() { return "#".into(); } if let A::V(n) = a { if let Some(Def::Num(x)) = c.defs.get(n) { if x.plain().is_some() { return n.as_str().into(); } } } J::Null }

// ---------------------------------------------------------------- the whole picture
pub fn plot(a: &J) -> J {
    let k = |n: &str, d: f64| a.get(n).num().unwrap_or(d).clamp(1e-9, 1e12); let side = |n: &str| a.get(n).n().clamp(20.0, 8000.0); let w = Win { x: a.get("x").n(), y: a.get("y").n(), kx: k("k", 40.0), ky: k("ky", k("k", 40.0)), w: side("w"), h: side("h") }; let deg = a.get("deg").b(); let src = &a.get("rows").arr()[..a.get("rows").arr().len().min(200)];
    let fns: HashSet<String> = src.iter().filter_map(|r| heading(r.get("s").s())).collect(); let mut c = C { defs: HashMap::new(), done: HashMap::new(), stack: vec![], next: 4, size: 0, miss: BTreeSet::new(), deg };
    let rows: Vec<Option<Res<Cmp>>> = src.iter().map(|r| { let s = r.get("s").s(); if s.trim().is_empty() || !r.get("cols").is_null() { None } else if s.len() > 1500 { Some(no("That line is too long")) } else { Some(line(s, &fns)) } }).collect(); let mut dup: HashSet<usize> = HashSet::new();
    // a letter on its own side names a value; r is a name only when another line needs it, otherwise it is polar
    let wants_r = rows.iter().flatten().flatten().any(|l| { let mut o = BTreeSet::new(); l.a.iter().skip(if matches!(&l.a[0], A::V(_)) { 1 } else { 0 }).for_each(|a| a.names(&mut o)); o.contains("r") }); let polar = |l: &Cmp| { let mut o = BTreeSet::new(); l.a[1].names(&mut o); o.contains("θ") || !wants_r };
    let names = |l: &Cmp| -> Option<String> { match (&l.a[0], l.o.as_slice()) { (A::V(n), ['=']) if n != "x" && n != "y" && n != "e" && n != "π" && n != "θ" && !(n == "r" && polar(l)) => Some(n.clone()), _ => None } };
    for (i, l) in rows.iter().enumerate() { if let Some(Ok(l)) = l { let (n, d) = if let Some(n) = names(l) { (n, Def::Num(l.a[1].clone())) } else if let (A::Call(n, 0, v), ['=']) = (&l.a[0], l.o.as_slice()) { let p: Vec<String> = v.iter().filter_map(|a| if let A::V(p) = a { Some(p.clone()) } else { None }).collect(); if p.len() != v.len() { continue; } (n.clone(), Def::Fun(p, l.a[1].clone())) } else { continue }; if c.defs.contains_key(&n) { dup.insert(i); } else { c.defs.insert(n, d); } } }
    // tables come next, since anything may use their columns
    let none: Sc = vec![]; let mut tables: HashMap<usize, (Vec<Vec<f64>>, String)> = HashMap::new();
    for (i, r) in src.iter().enumerate() { let cols = r.get("cols").arr(); if cols.is_empty() { continue; } let mut out: Vec<Vec<f64>> = vec![]; let mut err = String::new(); let rows = cols.iter().map(|c| c.get("v").arr().len()).max().unwrap_or(0).min(1000); let mut local: Sc = vec![];
        for (j, col) in cols.iter().enumerate() { let h = col.get("h").s(); let head = line(h, &fns).ok().and_then(|l| if l.o.is_empty() { Some(l.a[0].clone()) } else { None }); let name = match &head { Some(A::V(n)) if !c.defs.contains_key(n) && n != "e" && n != "π" && !local.iter().any(|l| l.0 == *n) => Some(n.clone()), _ => None };
            let vals: Vec<f64> = if j == 0 || name.is_some() { (0..rows).map(|q| { let t = col.get("v").at(q).s(); if t.trim().is_empty() { return f64::NAN; } line(t, &fns).ok().filter(|l| l.o.is_empty()).and_then(|l| c.konst(&l.a[0], &none).ok()).unwrap_or(f64::NAN) }).collect() } else if let Some(h) = &head { match c.num(h, &local) { Ok(x) => { let mut e = c.env(); let v = x.all(&mut e); if x.len().is_none() { vec![v[0]; rows] } else { v } } Err(x) => { err = x; vec![f64::NAN; rows] } } } else { if !h.trim().is_empty() { err = "A column needs a name, such as y_1, or a rule, such as 2x_1".into(); } vec![f64::NAN; rows] };
            if let Some(n) = name { let kept: Vec<f64> = { let mut v = vals.clone(); while v.last().map_or(false, |x| x.is_nan()) { v.pop(); } v }; let x = V::S(X::L(Rc::new(kept))); if n != "x" && n != "y" { c.defs.insert(n.clone(), Def::Val(x.clone())); } local.push((n, x)); } out.push(vals); } tables.insert(i, (out, err)); }
    c.miss.clear(); let mut fits: HashMap<usize, Res<(Vec<(String, f64)>, f64)>> = HashMap::new(); for (i, l) in rows.iter().enumerate() { if let Some(Ok(l)) = l { if l.o == ['~'] { let f = c.fit(&l.a[0], &l.a[1]); c.miss.clear(); if let Ok(f) = &f { for (n, v) in &f.0 { c.defs.entry(n.clone()).or_insert(Def::Val(V::S(X::N(*v)))); } } fits.insert(i, f); } } }
    let base = |c: &C, more: bool| -> Sc { let mut s: Sc = vec![("x".into(), V::S(X::S(0))), ("y".into(), V::S(X::S(1)))]; if more { for (i, n) in ["t", "θ"].iter().enumerate() { if !c.defs.contains_key(*n) { s.push((n.to_string(), V::S(X::S(2 + i)))); } } } s };
    let mut curves: Vec<(usize, Cv)> = vec![]; let mut out: Vec<J> = vec![]; let turn = if deg { 360.0 } else { 2.0 * PI };
    for (i, l) in rows.iter().enumerate() {
        let r = &src[i]; let hide = r.get("off").b(); let mut o = obj! { "kind" => "" }; c.size = 0; c.miss.clear();
        if let Some((cols, err)) = tables.get(&i) { o.set("kind", "table"); o.set("err", err.as_str()); o.set("cols", cols.iter().map(|v| v.iter().map(|x| if x.is_finite() { show(*x) } else { String::new() }).collect::<Vec<_>>()).collect::<Vec<_>>()); if !hide { let mut p: Vec<J> = vec![]; for (j, v) in cols.iter().enumerate().skip(1) { if r.get("cols").at(j).get("off").b() { continue; } for (q, y) in v.iter().enumerate() { let x = cols[0].get(q).copied().unwrap_or(f64::NAN); if ok((x, *y)) { p.push(vec![x, *y, j as f64, q as f64].into()); } } } o.set("pts", p); } out.push(o); continue; }
        let l = match l { None => { out.push(o); continue; } Some(Err(e)) => { o.set("err", e.as_str()); out.push(o); continue; } Some(Ok(l)) => l };
        let res: Res<()> = (|| {
            if dup.contains(&i) { return no("This is already defined on another line"); } let range = |c: &mut C, o: &mut J| -> (f64, f64) { let mut v = [0.0, turn]; for q in 0..2 { if let Some(x) = line(r.get("t").at(q).s(), &fns).ok().and_then(|l| c.konst(&l.a[0], &none).ok()) { v[q] = x; } } o.set("par", true); (v[0], v[1]) };
            let eq = l.o == ['=']; let mut name = names(l);
            if l.o == ['~'] {
                let f = match &fits[&i] { Ok(f) => f, Err(e) => return Err(e.clone()) }; o.set("kind", "fit"); o.set("fit", f.0.iter().map(|(n, v)| obj! { "n" => n, "v" => show(*v) }).collect::<Vec<_>>()); o.set("r2", neat(f.1, 5.0)); let mut ns = BTreeSet::new(); l.a[1].names(&mut ns); let lists: Vec<String> = ns.into_iter().filter(|n| matches!(c.defs.get(n), Some(Def::Val(V::S(X::L(_)))))).collect(); if lists.len() == 1 && !hide { let mut sc: Sc = f.0.iter().map(|(n, v)| (n.clone(), V::S(X::N(*v)))).collect(); sc.push((lists[0].clone(), V::S(X::S(0)))); let f = c.num(&l.a[1], &sc)?; let mut e = c.env(); let mut p = Pen::new(&w); p.curve(&mut |u| { let x = w.inv(u, 0.0).0; let y = y_of(&f, &mut e, x); w.px(x, y) }, 0.0, w.w, (w.w / 2.0) as usize); o.set("p", p.o); curves.push((i, Cv::Y(f))); } return Ok(());
            }
            let body = if l.o.is_empty() { Some(&l.a[0]) } else if name.is_some() { Some(&l.a[1]) } else if eq { match &l.a[0] { A::Call(n, 0, v) if matches!(c.defs.get(n), Some(Def::Fun(..))) && v.iter().all(|a| matches!(a, A::V(_))) => { let A::V(p) = &v[0] else { unreachable!() }; o.set("fn", n.as_str()); if v.len() != 1 || p != "x" { let sc: Sc = v.iter().enumerate().map(|(i, a)| (if let A::V(p) = a { p.clone() } else { String::new() }, V::S(X::S(i.min(3))))).collect(); c.c(&l.a[1], &sc)?; o.set("kind", "fn"); return Ok(()); } name = Some(n.clone()); None } _ => None } } else { None };
            // y = ..., x = ..., r = ...
            let solo = match &l.a[0] { A::V(n) if eq => n.as_str(), A::Call(..) if eq && name.is_some() => "y", _ => "" };
            if body.is_none() && ["x", "y"].contains(&solo) {
                let s = if solo == "y" { 1 } else { 0 }; let sc = if matches!(l.a[0], A::Call(..)) { vec![("x".to_string(), V::S(X::S(0)))] } else { base(&c, false) }; let f = c.num(&l.a[1], &sc)?;
                if !f.uses(s, false) && (solo == "y" || !f.uses(s, true)) {
                    if solo == "y" && name.is_none() && f.len().is_none() && !f.uses(0, true) { let mut e = c.env(); o.set("val", show(f.ev(&mut e))); o.set("flat", l.a[1].plain().is_some()); } o.set("kind", solo); if hide { return Ok(()); } let n = f.len().unwrap_or(1).min(60); let mut e = c.env(); let mut p = Pen::new(&w);
                    for q in 0..n { e.ix = q; if solo == "y" { p.curve(&mut |u| { let x = w.inv(u, 0.0).0; let y = y_of(&f, &mut e, x); w.px(x, y) }, 0.0, w.w, (w.w / 2.0) as usize); } else { p.curve(&mut |u| { let y = w.inv(0.0, u).1; e.s[1] = y; let x = f.ev(&mut e); w.px(x, y) }, 0.0, w.h, (w.h / 2.0) as usize); } } o.set("p", p.o); e.ix = 0;
                    if solo == "y" && r.get("d").b() { let mut p = Pen::new(&w); for q in 0..n { e.ix = q; p.curve(&mut |u| { let x = w.inv(u, 0.0).0; let m = slope_of(&f, x, &mut e, w.kx); w.px(x, m) }, 0.0, w.w, (w.w / 2.0) as usize); } o.set("dv", p.o); e.ix = 0; }
                    if solo == "y" && r.get("ar").b() { let v: Vec<f64> = (0..2).map(|q| line(r.get("ar").at(q).s(), &fns).ok().and_then(|l| c.konst(&l.a[0], &none).ok()).unwrap_or(f64::NAN)).collect(); let (p, q) = (v[0], v[1]); if ok((p, q)) { let mut s = String::new(); let z = |v: f64| v.clamp(-3.0 * w.h, 4.0 * w.h); let b = w.px(p, 0.0); let _ = write!(s, "M{:.1} {:.1}", b.0, z(b.1)); for n in 0..=300 { let x = p + (q - p) * n as f64 / 300.0; let y = y_of(&f, &mut e, x); if y.is_finite() { let b = w.px(x, y); let _ = write!(s, "L{:.1} {:.1}", b.0, z(b.1)); } } let b = w.px(q, 0.0); let _ = write!(s, "L{:.1} {:.1}Z", b.0, z(b.1)); e.fine = true; let v = if q < p { -X::area(&f, 0, q, p, &mut e) } else { X::area(&f, 0, p, q, &mut e) }; e.fine = false; o.set("area", obj! { "p" => s, "h" => mathml(&format!("\\int_{{{}}}^{{{}}}y\\,dx=", nm(round(p, 4.0)), nm(round(q, 4.0)))), "v" => if v.is_finite() { show(round(v, 9.0)) } else { "undefined".into() }, "fr" => exact(v) }); } }
                    curves.push((i, if solo == "y" { Cv::Y(f) } else { Cv::X(f) })); return Ok(());
                }
            } else if solo == "r" && body.is_none() {
                let sc = base(&c, true); let f = c.num(&l.a[1], &sc)?; o.set("kind", "polar"); let (a, b) = range(&mut c, &mut o); if hide { return Ok(()); } let mut e = c.env(); let mut p = Pen::new(&w); for q in 0..f.len().unwrap_or(1).min(40) { e.ix = q; p.curve(&mut |t| { e.s[3] = t; e.s[2] = t; let r = f.ev(&mut e); let t = if deg { t / DEG } else { t }; w.px(r * t.cos(), r * t.sin()) }, a, b, 900); } o.set("p", p.o); return Ok(());
            }
            let Some(body) = body else {
                let sc = base(&c, false); let mut v = vec![]; for a in &l.a { v.push(c.num(a, &sc)?); } let free = v.iter().any(|x| x.uses(0, true) || x.uses(1, true));
                if !free { let mut e = c.env(); let s: Vec<f64> = v.iter().map(|x| x.ev(&mut e)).collect(); let t = l.o.iter().enumerate().all(|(q, o)| match o { '<' => s[q] < s[q + 1], '>' => s[q] > s[q + 1], '≤' => s[q] <= s[q + 1], '≥' => s[q] >= s[q + 1], _ => (s[q] - s[q + 1]).abs() < 1e-9 * (1.0 + s[q].abs()) }); if c.miss.is_empty() { o.set("kind", "truth"); o.set("truth", t); } return Ok(()); }
                if l.o.len() > 1 && l.o.contains(&'=') { return no("Use one = sign per line"); } let diff = |a: &X, b: &X| X::Op('-', bx(a.clone()), bx(b.clone())); o.set("kind", if eq { "imp" } else { "ineq" }); if hide { return Ok(()); } let mut e = c.env(); let n = v.iter().filter_map(|x| x.len()).min().unwrap_or(1).min(12); let (mut p, mut s) = (String::new(), String::new());
                if eq { let f = diff(&v[0], &v[1]); for q in 0..n { e.ix = q; p += &contour(&w, &mut |x, y| { e.s[0] = x; e.s[1] = y; f.ev(&mut e) }, false).0; } e.ix = 0; curves.push((i, Cv::I(f))); }
                else { let fs: Vec<X> = l.o.iter().enumerate().map(|(q, o)| if "<≤".contains(*o) { diff(&v[q + 1], &v[q]) } else { diff(&v[q], &v[q + 1]) }).collect(); for q in 0..n { e.ix = q; let z = contour(&w, &mut |x, y| { e.s[0] = x; e.s[1] = y; let mut m = f64::INFINITY; for f in &fs { let v = f.ev(&mut e); if v.is_nan() { return v; } m = m.min(v); } m }, true); p += &z.0; s += &z.1; } e.ix = 0; o.set("dash", l.o.iter().any(|o| "<>".contains(*o))); if fs.len() == 1 { curves.push((i, Cv::I(fs.into_iter().next().unwrap()))); } } o.set("p", p); if !s.is_empty() { o.set("fill", s); } return Ok(());
            };
            // a value, a point, a list, a shape, or something to plot
            if let Some(n) = &name { o.set("name", n.as_str()); if let Some(v) = body.plain() { o.set("kind", "slider"); o.set("v", v); return Ok(()); } } let sc = if name.is_some() { vec![] } else { base(&c, false) }; let mut v = c.c(body, &sc)?;
            if name.is_none() && c.miss.contains("t") && matches!(v, V::P(..)) { c.miss.clear(); let sc = base(&c, true); v = c.c(body, &sc)?; }
            if name.is_some() && (c.miss.contains("x") || c.miss.contains("y")) { let n = name.unwrap(); return no(format!("{n} is a single value here. For a function, write {n}(x) = …")); }
            match v {
                V::Poly(ps) => { o.set("kind", "shape"); if hide { return Ok(()); } let mut e = c.env(); let q: Vec<Pt> = ps.iter().map(|p| { let (x, y) = (p.0.ev(&mut e), p.1.ev(&mut e)); w.px(x, y) }).filter(|p| ok(*p)).collect(); let mut s = String::new(); for (i, p) in q.iter().enumerate() { let _ = write!(s, "{}{:.2} {:.2}", if i == 0 { 'M' } else { 'L' }, p.0.clamp(-1e5, 1e5), p.1.clamp(-1e5, 1e5)); } if !s.is_empty() { s.push('Z'); } o.set("fill", s.as_str()); o.set("p", s); }
                V::P(x, y) if x.uses(2, true) || y.uses(2, true) => { o.set("kind", "par"); let (a, b) = range(&mut c, &mut o); if hide { return Ok(()); } let mut e = c.env(); let mut p = Pen::new(&w); for q in 0..x.len().or(y.len()).unwrap_or(1).min(40) { e.ix = q; p.curve(&mut |t| { e.s[2] = t; let (x, y) = (x.ev(&mut e), y.ev(&mut e)); w.px(x, y) }, a, b, 900); } o.set("p", p.o); }
                V::P(x, y) => { if x.uses(0, true) || x.uses(1, true) || y.uses(0, true) || y.uses(1, true) { return no("For a curve, use t inside the bracket, as in (cos(t), sin(t))"); } o.set("kind", "pts"); let mut e = c.env(); let n = match (x.len(), y.len()) { (None, None) => { if let A::Pair(p) = body { o.set("mv", vec![handle(&p[0], &c), handle(&p[1], &c)]); } 1 } (a, b) => a.unwrap_or(usize::MAX).min(b.unwrap_or(usize::MAX)).min(3000) }; if hide { return Ok(()); } let p: Vec<J> = (0..n).filter_map(|q| { e.ix = q; let (x, y) = (x.ev(&mut e), y.ev(&mut e)); if ok((x, y)) { Some(vec![x, y].into()) } else { None } }).collect(); if p.is_empty() && n > 0 { return no("This point is undefined"); } o.set("pts", p); }
                V::S(f) => {
                    if f.uses(1, true) && name.is_none() { return no("Add = or < to plot this, as in x + y = 5"); }
                    if f.uses(0, true) && name.is_none() { o.set("kind", "y"); if hide { return Ok(()); } let mut e = c.env(); let mut p = Pen::new(&w); for q in 0..f.len().unwrap_or(1).min(60) { e.ix = q; p.curve(&mut |u| { let x = w.inv(u, 0.0).0; let y = y_of(&f, &mut e, x); w.px(x, y) }, 0.0, w.w, (w.w / 2.0) as usize); } o.set("p", p.o); curves.push((i, Cv::Y(f))); return Ok(()); }
                    let mut e = c.env(); e.fine = true; if !c.miss.is_empty() { return Ok(()); } o.set("kind", if f.len().is_some() { "list" } else { "val" }); if f.len().is_some() { let v = f.all(&mut e); o.set("val", format!("[{}{}]", v.iter().take(12).map(|v| show(*v)).collect::<Vec<_>>().join(", "), if v.len() > 12 { format!(", … {} in all", v.len()) } else { String::new() })); } else { let v = f.ev(&mut e); o.set("val", if v.is_infinite() { if v > 0.0 { "∞".into() } else { "−∞".to_string() } } else { show(round(v, 12.0)) }); if !matches!(body, A::N(_)) { o.set("fr", exact(v)); } o.set("flat", body.plain().is_some()); }
                }
            } Ok(())
        })();
        if let Err(e) = res { o.set("err", e); o.set("kind", ""); o.remove("p"); } if !c.miss.is_empty() { o.set("miss", c.miss.iter().cloned().collect::<Vec<_>>()); } out.push(o);
    }
    let mut o = obj! { "rows" => out }; let mut e = c.env();
    // the places worth knowing: on the chosen line, or on every line when they are all wanted
    let mut on: Vec<usize> = if a.get("pts").b() { curves.iter().map(|c| c.0).collect() } else { a.get("sel").num().map(|s| s as usize).into_iter().collect() }; on.dedup(); on.truncate(16);
    if !on.is_empty() { let m = a.get("in").num().unwrap_or(1.0).clamp(0.1, 1.0); let v = Win { w: w.w * m, h: w.h * m, ..w }; let mut l: Vec<J> = vec![]; for i in on { for mut k in keys(&v, i, &curves, &mut e) { if l.iter().any(|x| x.get("t").s() == k.get("t").s() && x.get("k").s() == k.get("k").s() && k.get("k").s() == "Intersection") { continue; } k.set("i", i); l.push(k); } } o.set("keys", l); }
    let t = a.get("at"); if !t.is_null() { if let Some((_, cv)) = curves.iter().find(|c| c.0 == t.get("i").n() as usize) { let (x, y) = (t.get("x").n(), t.get("y").n()); let p = match cv { Cv::Y(f) => { let v = y_of(f, &mut e, x); (x, v) } Cv::X(f) => { e.s[1] = y; (f.ev(&mut e), y) } Cv::I(_) => near(&w, cv, &mut e, x, y) }; if ok(p) { let m = match cv { Cv::Y(f) => slope_of(f, p.0, &mut e, w.kx), _ => f64::NAN }; o.set("at", obj! { "x" => p.0, "y" => p.1, "t" => spot(&w, p.0, p.1), "m" => if m.is_finite() && m.abs() < 1e6 { Some(neat(m, 3.0)) } else { None } }); } } } o
}
/// The gradient of y = f(x), with a step that suits how far in the window is zoomed.
fn slope_of(f: &X, x: f64, e: &mut E, k: f64) -> f64 { let h = (1e-4 * x.abs().max(1.0)).min(0.2 / k).max(1e-7 * x.abs().max(1.0)); let mut g = |d: f64| y_of(f, e, x + d); (8.0 * (g(h) - g(-h)) - (g(2.0 * h) - g(-2.0 * h))) / (12.0 * h) }
/// The place on a curve nearest to a point.
fn near(w: &Win, c: &Cv, e: &mut E, x: f64, y: f64) -> Pt { let mut p = w.px(x, y); for _ in 0..30 { let mut f = |a: f64, b: f64| { let q = w.inv(a, b); c.f(e, q.0, q.1) }; let h = 0.05; let z = f(p.0, p.1); let (gx, gy) = ((f(p.0 + h, p.1) - f(p.0 - h, p.1)) / (2.0 * h), (f(p.0, p.1 + h) - f(p.0, p.1 - h)) / (2.0 * h)); let d = gx * gx + gy * gy; if !(d > 0.0) || !z.is_finite() { return (f64::NAN, 0.0); } let s = z / d; p = (p.0 - s * gx, p.1 - s * gy); if (s * gx).hypot(s * gy) < 1e-6 { break; } } w.inv(p.0, p.1) }
