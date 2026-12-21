//! Reads typed mathematics: tokeniser, parser, evaluator, and conversion back to LaTeX.
use crate::maths::*;
use std::collections::BTreeSet;
use std::f64::consts::{E, PI};

pub type Res<T> = Result<T, String>;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum F { Sin, Cos, Tan, Sec, Cosec, Cot, Arcsin, Arccos, Arctan, Ln, Log, Exp, Sqrt, Cbrt, Abs, Floor, Sinh, Cosh, Tanh, Sech, Cosech, Coth, Arsinh, Arcosh, Artanh }
use F::*;
const FNS: [(F, &str); 25] = [(Sinh, "sinh"), (Cosh, "cosh"), (Tanh, "tanh"), (Sech, "sech"), (Cosech, "cosech"), (Coth, "coth"), (Arsinh, "arsinh"), (Arcosh, "arcosh"), (Artanh, "artanh"),(Sin, "sin"), (Cos, "cos"), (Tan, "tan"), (Sec, "sec"), (Cosec, "cosec"), (Cot, "cot"), (Arcsin, "arcsin"), (Arccos, "arccos"), (Arctan, "arctan"), (Ln, "ln"), (Log, "log"), (Exp, "exp"), (Sqrt, "sqrt"), (Cbrt, "cbrt"), (Abs, "abs"), (Floor, "floor")];
impl F {
    fn name(self) -> &'static str { FNS.iter().find(|f| f.0 == self).unwrap().1 }
    fn trig(self) -> bool { matches!(self, Sin | Cos | Tan | Sec | Cosec | Cot) }
    fn arc(self) -> bool { matches!(self, Arcsin | Arccos | Arctan) }
    pub fn at(self, x: f64) -> f64 {
        match self { Sin => x.sin(), Cos => x.cos(), Tan => x.tan(), Sec => 1.0 / x.cos(), Cosec => 1.0 / x.sin(), Cot => 1.0 / x.tan(), Arcsin => x.asin(), Arccos => x.acos(), Arctan => x.atan(), Ln => x.ln(), Log => x.log10(), Exp => x.exp(), Sqrt => x.sqrt(), Cbrt => x.cbrt(), Abs => x.abs(), Floor => x.floor(), Sinh => x.sinh(), Cosh => x.cosh(), Tanh => x.tanh(), Sech => 1.0 / x.cosh(), Cosech => 1.0 / x.sinh(), Coth => 1.0 / x.tanh(), Arsinh => x.asinh(), Arcosh => x.acosh(), Artanh => x.atanh() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ast {
    N(f64, String), V(String), Neg(Box<Ast>), Fact(Box<Ast>),
    Add(Box<Ast>, Box<Ast>), Sub(Box<Ast>, Box<Ast>), Mul(Box<Ast>, Box<Ast>), Div(Box<Ast>, Box<Ast>), Pow(Box<Ast>, Box<Ast>),
    Fun(F, Box<Ast>), LogB(Box<Ast>, Box<Ast>), Choose(bool, Box<Ast>, Box<Ast>),
}
use Ast::*;
fn bx(a: Ast) -> Box<Ast> { Box::new(a) }

#[derive(Clone, Debug, PartialEq)]
enum Tok { Num(f64, String), Id(String), Fn(F), Fn2(bool), Op(char) }

const NAMES: [&str; 39] = ["arcsinh", "arccosh", "arctanh", "arsinh", "arcosh", "artanh", "cosech", "asinh", "acosh", "atanh", "sinh", "cosh", "tanh", "sech", "coth","arcsin", "arccos", "arctan", "cosec", "floor", "asin", "acos", "atan", "sqrt", "cbrt", "theta", "sin", "cos", "tan", "sec", "csc", "cot", "log", "exp", "abs", "nCr", "nPr", "ln", "pi"];

fn tokens(src: &str) -> Res<Vec<Tok>> {
    let mut s = String::new();
    for c in src.chars() {
        match c {
            '−' | '–' | '—' => s.push('-'), '×' | '·' | '∙' => s.push('*'), '÷' => s.push('/'), '√' => s.push_str("sqrt"), '²' => s.push_str("^2"), '³' => s.push_str("^3"), '⁴' => s.push_str("^4"),
            '½' => s.push_str("(1/2)"), '¼' => s.push_str("(1/4)"), '¾' => s.push_str("(3/4)"), '°' => {}, '{' | '[' => s.push('('), '}' | ']' => s.push(')'), c => s.push(c),
        }
    }
    let s: Vec<char> = s.replace("**", "^").chars().collect();
    let (mut t, mut i) = (vec![], 0);
    while i < s.len() {
        let c = s[i];
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_digit() || (c == '.' && s.get(i + 1).map_or(false, |d| d.is_ascii_digit())) {
            let st = i; while i < s.len() && s[i].is_ascii_digit() { i += 1; }
            if i < s.len() && s[i] == '.' { i += 1; while i < s.len() && s[i].is_ascii_digit() { i += 1; } }
            let n: String = s[st..i].iter().collect(); t.push(Tok::Num(n.parse().unwrap_or(f64::NAN), n)); continue;
        }
        if ('\u{e000}'..='\u{e0ff}').contains(&c) { t.push(Tok::Id(c.to_string())); i += 1; continue; } // a part the calculator has already worked out
        if c == 'θ' { t.push(Tok::Id("theta".into())); i += 1; continue; }
        if c == 'π' { t.push(Tok::Id("pi".into())); i += 1; continue; }
        if c.is_ascii_alphabetic() {
            let rest: String = s[i..s.len().min(i + 7)].iter().collect();
            let nm = NAMES.iter().find(|n| rest.starts_with(**n) || (**n != "nCr" && **n != "nPr" && n.len() > 2 && c.is_ascii_uppercase() && rest.len() >= n.len() && rest[..n.len()].to_lowercase() == **n));
            match nm {
                Some(n) => {
                    let v = match *n { "csc" => "cosec", "asin" => "arcsin", "acos" => "arccos", "atan" => "arctan", "arcsinh" | "asinh" => "arsinh", "arccosh" | "acosh" => "arcosh", "arctanh" | "atanh" => "artanh", x => x };
                    t.push(match FNS.iter().find(|f| f.1 == v) { Some(f) => Tok::Fn(f.0), None if v == "nCr" => Tok::Fn2(true), None if v == "nPr" => Tok::Fn2(false), None => Tok::Id(v.into()) });
                    i += n.len();
                }
                None => { t.push(Tok::Id(c.to_string())); i += 1; }
            }
            continue;
        }
        if "+-*/^()|!,_=<>".contains(c) { t.push(Tok::Op(c)); i += 1; continue; }
        return Err(format!("Unexpected character “{c}”"));
    }
    Ok(t)
}

struct P { t: Vec<Tok>, p: usize, abs: usize }
impl P {
    fn op(&self, c: char) -> bool { self.t.get(self.p) == Some(&Tok::Op(c)) }
    fn take(&mut self, c: char) -> bool { let y = self.op(c); if y { self.p += 1; } y }
    fn eat(&mut self, c: char) -> Res<()> { if self.take(c) { Ok(()) } else { Err(if c == ')' { "Missing closing bracket" } else { "Something is missing" }.into()) } }
    fn starts(&self) -> bool { match self.t.get(self.p) { Some(Tok::Op('(')) => true, Some(Tok::Op('|')) => self.abs == 0, Some(Tok::Op(_)) | None => false, _ => true } }
    fn sum(&mut self) -> Res<Ast> { let mut a = self.term()?; loop { if self.take('+') { a = Add(bx(a), bx(self.term()?)); } else if self.take('-') { a = Sub(bx(a), bx(self.term()?)); } else { return Ok(a); } } }
    fn term(&mut self) -> Res<Ast> { let mut a = self.unary()?; loop { if self.take('*') { a = Mul(bx(a), bx(self.unary()?)); } else if self.take('/') { a = Div(bx(a), bx(self.unary()?)); } else if self.starts() { a = Mul(bx(a), bx(self.power()?)); } else { return Ok(a); } } }
    fn unary(&mut self) -> Res<Ast> { if self.take('-') { Ok(Neg(bx(self.unary()?))) } else if self.take('+') { self.unary() } else { self.power() } }
    fn power(&mut self) -> Res<Ast> { let b = self.postfix()?; if self.take('^') { Ok(Pow(bx(b), bx(self.expo()?))) } else { Ok(b) } }
    fn expo(&mut self) -> Res<Ast> { if self.take('-') { Ok(Neg(bx(self.expo()?))) } else if self.take('+') { self.expo() } else { self.power() } }
    fn postfix(&mut self) -> Res<Ast> { let mut a = self.atom()?; while self.take('!') { a = Fact(bx(a)); } Ok(a) }
    fn arg(&mut self, tight: bool) -> Res<Ast> {
        if self.take('(') { let a = self.sum()?; self.eat(')')?; return Ok(a); }
        if tight { return self.power(); }
        if self.take('-') { return Ok(Neg(bx(self.arg(false)?))); }
        if !self.starts() { return Err("A function needs something to act on".into()); }
        let mut a = self.power()?;
        while self.starts() && !self.op('(') && !matches!(self.t[self.p], Tok::Fn(_)) { a = Mul(bx(a), bx(self.power()?)); }
        Ok(a)
    }
    fn atom(&mut self) -> Res<Ast> {
        let k = match self.t.get(self.p) { Some(k) => k.clone(), None => return Err("The expression is incomplete".into()) };
        self.p += 1;
        match k {
            Tok::Num(v, s) => Ok(N(v, s)),
            Tok::Id(v) => Ok(V(v)),
            Tok::Op('(') => { let a = self.sum()?; self.eat(')')?; Ok(a) }
            Tok::Op('|') => { self.abs += 1; let a = self.sum()?; self.eat('|')?; self.abs -= 1; Ok(Fun(Abs, bx(a))) }
            Tok::Fn2(c) => { self.eat('(')?; let a = self.sum()?; self.eat(',')?; let b = self.sum()?; self.eat(')')?; Ok(Choose(c, bx(a), bx(b))) }
            Tok::Fn(f) => {
                if f == Log && self.take('_') { let b = self.atom()?; return Ok(LogB(bx(b), bx(self.arg(false)?))); }
                if self.take('^') {
                    let e = self.expo()?;
                    if let Neg(x) = &e { if matches!(**x, N(v, _) if v == 1.0) { let inv = match f { Sin => Some(Arcsin), Cos => Some(Arccos), Tan => Some(Arctan), Sinh => Some(Arsinh), Cosh => Some(Arcosh), Tanh => Some(Artanh), _ => None }; if let Some(g) = inv { return Ok(Fun(g, bx(self.arg(false)?))); } } }
                    return Ok(Pow(bx(Fun(f, bx(self.arg(false)?))), bx(e)));
                }
                Ok(Fun(f, bx(self.arg(f == Sqrt || f == Cbrt)?)))
            }
            Tok::Op(c) => Err(format!("Unexpected “{c}”")),
        }
    }
}
pub fn parse(src: &str) -> Res<Ast> {
    let t = tokens(src)?; if t.is_empty() { return Err("Nothing entered".into()); }
    let mut p = P { t, p: 0, abs: 0 }; let a = p.sum()?;
    match p.t.get(p.p) { None => Ok(a), Some(Tok::Op(')')) => Err("There is an extra closing bracket".into()), Some(x) => Err(format!("Unexpected “{}”", match x { Tok::Num(_, s) | Tok::Id(s) => s.clone(), Tok::Fn(f) => f.name().into(), Tok::Fn2(c) => if *c { "nCr" } else { "nPr" }.into(), Tok::Op(c) => c.to_string() })) }
}

/// Values for letters. `deg` switches trigonometry to degrees.
#[derive(Clone, Default)]
pub struct Env { pub v: Vec<(String, f64)>, pub deg: bool }
impl Env {
    pub fn of(v: &[(&str, f64)]) -> Env { Env { v: v.iter().map(|(a, b)| (a.to_string(), *b)).collect(), deg: false } }
    pub fn set(&mut self, k: &str, x: f64) { match self.v.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 = x, None => self.v.push((k.into(), x)) } }
}
/// Real powers, allowing odd roots of negatives when the power is a fraction.
pub fn rpow(b: f64, e: f64) -> f64 {
    if b < 0.0 && !is_int(e) { for d in [3.0, 5.0, 7.0, 9.0] { let n: f64 = e * d; if (n - rnd(n)).abs() < 1e-9 { return if rnd(n) % 2.0 != 0.0 { -1.0 } else { 1.0 } * (-b).powf(e); } } return f64::NAN; }
    b.powf(e)
}
pub fn ev(n: &Ast, env: &Env) -> f64 {
    match n {
        N(v, _) => *v,
        V(v) => match env.v.iter().find(|e| e.0 == *v) { Some(e) => e.1, None => match v.as_str() { "e" => E, "pi" => PI, _ => f64::NAN } },
        Add(a, b) => ev(a, env) + ev(b, env), Sub(a, b) => ev(a, env) - ev(b, env), Mul(a, b) => ev(a, env) * ev(b, env), Div(a, b) => ev(a, env) / ev(b, env),
        Pow(a, b) => rpow(ev(a, env), ev(b, env)), Neg(a) => -ev(a, env), Fact(a) => factorial(ev(a, env)),
        LogB(b, x) => ev(x, env).ln() / ev(b, env).ln(),
        Choose(c, a, b) => { let (a, b) = (ev(a, env), ev(b, env)); if *c { nCr(a, b) } else { nCr(a, b) * factorial(b) } }
        Fun(f, x) => {
            let x = ev(x, env);
            if env.deg { if f.trig() { let v = f.at(x * PI / 180.0); return if v.abs() < 1e-15 { 0.0 } else if v.abs() > 1e15 { f64::NAN } else { v }; } if f.arc() { return f.at(x) * 180.0 / PI; } }
            f.at(x)
        }
    }
}
pub fn vars(n: &Ast) -> BTreeSet<String> { let mut s = BTreeSet::new(); walk(n, &mut s); s }
fn walk(n: &Ast, o: &mut BTreeSet<String>) {
    match n { N(..) => {} V(v) => if v != "e" && v != "pi" { o.insert(v.clone()); }, Neg(a) | Fact(a) | Fun(_, a) => walk(a, o), Add(a, b) | Sub(a, b) | Mul(a, b) | Div(a, b) | Pow(a, b) | LogB(a, b) | Choose(_, a, b) => { walk(a, o); walk(b, o); } }
}
pub fn fn_of(s: impl AsRef<str>) -> Box<dyn Fn(f64) -> f64> { let a = parse(s.as_ref()).expect("expression in a question"); Box::new(move |x| ev(&a, &Env::of(&[("x", x)]))) }
pub fn val_str(s: &str) -> f64 { parse(s).map(|a| ev(&a, &Env::default())).unwrap_or(f64::NAN) }

// ---------------------------------------------------------------- back to LaTeX
/// The positive version of something that starts with a minus sign, so that the sign can be written in front.
fn minus(m: &Ast) -> Option<Ast> { match m { Neg(a) => Some((**a).clone()), Mul(a, b) => minus(a).map(|a| Mul(bx(a), b.clone())), Div(a, b) => minus(a).map(|a| Div(bx(a), b.clone())), _ => None } }
fn pr(m: &Ast) -> i32 { if minus(m).is_some() { return 1; } match m { Add(..) | Sub(..) | Neg(_) => 1, Mul(..) => 2, Div(..) => 5, Pow(..) => 4, _ => 9 } }
fn wrap(m: &Ast, min: i32) -> String { if pr(m) < min { format!("\\left({}\\right)", tex(m)) } else { tex(m) } }
fn lead(m: &Ast) -> bool { match m { N(..) | Div(..) => true, Mul(a, _) | Pow(a, _) => lead(a), _ => false } }
fn simple(m: &Ast) -> bool { match m { N(..) | V(_) | Fun(Abs, _) => true, Mul(a, b) => matches!(**a, N(..)) && matches!(**b, V(_)), _ => false } }
fn arg(m: &Ast) -> String { if simple(m) { " ".to_string() + &tex(m) } else { format!("\\left({}\\right)", tex(m)) } }
pub fn tex(m: &Ast) -> String {
    match m {
        N(v, s) => if s.is_empty() { js(*v) } else { s.clone() },
        V(v) => if v.len() > 1 { format!("\\{v}") } else { v.clone() },
        Add(a, b) => match minus(b) { Some(b) => tex(a) + "-" + &wrap(&b, 2), None => tex(a) + "+" + &tex(b) },
        Sub(a, b) => tex(a) + "-" + &wrap(b, 2),
        Neg(a) => "-".to_string() + &wrap(a, 2),
        Mul(..) | Div(..) if minus(m).is_some() => "-".to_string() + &wrap(&minus(m).unwrap(), 2),
        Mul(a, b) => wrap(a, 2) + if lead(b) && !(matches!(**b, Div(..)) && !matches!(**a, N(..))) { "\\times " } else { " " } + &wrap(b, 2),
        Div(a, b) => format!("\\frac{{{}}}{{{}}}", tex(a), tex(b)),
        Pow(a, b) => {
            if let Fun(f, x) = &**a { if !matches!(f, Sqrt | Abs | Cbrt) { return format!("\\{}^{{{}}}{}", f.name(), tex(b), arg(x)); } }
            if pr(a) < 9 || matches!(**a, LogB(..)) { format!("\\left({}\\right)^{{{}}}", tex(a), tex(b)) } else { format!("{{{}}}^{{{}}}", tex(a), tex(b)) }
        }
        Fact(a) => wrap(a, 9) + "!",
        LogB(b, x) => format!("\\log_{{{}}}{}", tex(b), arg(x)),
        Choose(true, a, b) => format!("\\binom{{{}}}{{{}}}", tex(a), tex(b)),
        Choose(false, a, b) => format!("{{}}^{{{}}}P_{{{}}}", tex(a), tex(b)),
        Fun(Sqrt, x) => format!("\\sqrt{{{}}}", tex(x)), Fun(Cbrt, x) => format!("\\sqrt[3]{{{}}}", tex(x)), Fun(Abs, x) => format!("\\left|{}\\right|", tex(x)), Fun(Exp, x) => format!("e^{{{}}}", tex(x)),
        Fun(f, x) => format!("\\{}{}", f.name(), arg(x)),
    }
}
/// Drop factors of 1 and powers of 1, which the question generators leave behind.
pub fn tidy(m: &Ast) -> Ast {
    let t = |a: &Ast| bx(tidy(a)); let one = |a: &Ast| matches!(a, N(v, _) if *v == 1.0);
    match m {
        Mul(a, b) => { let (a, b) = (t(a), t(b)); if one(&a) { *b } else if one(&b) { *a } else if matches!(&*a, Neg(x) if one(x)) { Neg(b) } else { Mul(a, b) } }
        Div(a, b) if one(b) => tidy(a), Pow(a, b) if one(b) => tidy(a),
        Neg(a) => Neg(t(a)), Fact(a) => Fact(t(a)), Add(a, b) => Add(t(a), t(b)), Sub(a, b) => Sub(t(a), t(b)), Div(a, b) => Div(t(a), t(b)), Pow(a, b) => Pow(t(a), t(b)), Fun(f, a) => Fun(f.clone(), t(a)), LogB(a, b) => LogB(t(a), t(b)), _ => m.clone(),
    }
}
/// LaTeX for typed text; used for model answers, so the text must be valid.
#[allow(non_snake_case)]
pub fn texOf(s: impl AsRef<str>) -> String { match parse(s.as_ref()) { Ok(a) => tex(&tidy(&a)), Err(e) => panic!("{e}: {}", s.as_ref()) } }
