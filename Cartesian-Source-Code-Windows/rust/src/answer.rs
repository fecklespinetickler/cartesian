//! Answers: how each kind is displayed, what a correct typed entry looks like, and marking.
use crate::expr::*;
use crate::maths::*;

/// A value given either as a number or as exact typed text such as `3/4` or `2*sqrt(5)`.
#[derive(Clone, Debug)]
pub enum Val { N(f64), S(String) }
impl From<f64> for Val { fn from(x: f64) -> Val { Val::N(x) } }
impl From<String> for Val { fn from(x: String) -> Val { Val::S(x) } }
impl From<&String> for Val { fn from(x: &String) -> Val { Val::S(x.clone()) } }
impl From<&str> for Val { fn from(x: &str) -> Val { Val::S(x.into()) } }
impl Val { pub fn get(&self) -> f64 { match self { Val::N(x) => *x, Val::S(s) => val_str(s) } } }
#[macro_export]
macro_rules! vals { ($($x:expr),* $(,)?) => { vec![$($crate::answer::Val::from($x)),*] } }
pub fn vals_of<T: Clone + Into<Val>>(a: &[T]) -> Vec<Val> { a.iter().cloned().map(Into::into).collect() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Num, Expr, Set, Pt, Vec, Eqn, Ineq, Mc, Written, /** rows split by ; */ Mat, /** complex numbers, in any order */ Cx }

#[derive(Clone, Debug)]
pub struct Ans {
    pub kind: Kind, vals: Vec<Val>, text: String, pub opts: Vec<String>, pub right: usize, pub vars: Vec<String>,
    sf: Option<f64>, dp: Option<f64>, tol: Option<f64>, pub unit: String, pre: Option<String>, shown: String, lo: f64, hi: f64, c: bool, pub cols: usize, pub fam: Vec<String>,
}
impl Ans { /// How many rows a matrix has.
    pub fn rows(&self) -> usize { self.vals.len() / self.cols.max(1) } }
fn new(kind: Kind) -> Ans { Ans { kind, vals: vec![], text: String::new(), opts: vec![], right: 0, vars: vec![], sf: None, dp: None, tol: None, unit: String::new(), pre: None, shown: String::new(), lo: 0.3, hi: 2.3, c: false, cols: 1, fam: vec![] } }
pub fn num(v: impl Into<Val>) -> Ans { let mut a = new(Kind::Num); a.vals = vec![v.into()]; a }
/// Expression in x (or other letters) compared numerically.
pub fn expr(s: impl Into<String>) -> Ans { let mut a = new(Kind::Expr); a.text = s.into(); a.vars = vec!["x".into()]; a }
/// Unordered set of solutions.
pub fn set(v: Vec<Val>) -> Ans { let mut a = new(Kind::Set); a.vals = v; a }
/// Ordered values such as coordinates.
pub fn pt(v: Vec<Val>) -> Ans { let mut a = new(Kind::Pt); a.vals = v; a }
/// A matrix, given row by row.
pub fn mat(cols: usize, v: Vec<Val>) -> Ans { let mut a = new(Kind::Mat); a.vals = v; a.cols = cols; a }
/// One or more complex numbers, as typed text such as "3-2i" or "2e^(i*pi/3)".
pub fn cx(v: Vec<String>) -> Ans { let mut a = new(Kind::Cx); a.vals = v.into_iter().map(Val::S).collect(); a }
pub fn vec_(v: &[f64]) -> Ans { let mut a = new(Kind::Vec); a.vals = vals_of(v); a }
/// Equation of a line or curve in x and y, in any equivalent form.
pub fn eqn(s: impl Into<String>) -> Ans { let mut a = new(Kind::Eqn); a.text = s.into(); a }
pub fn ineq(s: impl Into<String>, v: &str) -> Ans { let mut a = new(Kind::Ineq); a.text = s.into(); a.vars = vec![v.into()]; a }
pub fn mc(opts: Vec<String>, right: f64) -> Ans { let mut a = new(Kind::Mc); a.opts = opts; a.right = right as usize; a }
/// Proof or explanation, marked by the student against the mark scheme.
pub fn written() -> Ans { new(Kind::Written) }
/// Mechanics answer: 2 or 3 significant figures accepted.
pub fn mech(v: f64, unit: &str) -> Ans { num(v).tol((0.55 * 10f64.powf(v.abs().log10().floor() - 1.0)).max(1e-9)).show(sf(v, 3.0)).unit(unit) }
pub fn mcq(r: &mut Rng, right: impl AsRef<str>, wrong: Vec<String>) -> Ans { let mut o = vec![right.as_ref().to_string()]; o.extend(wrong); let o = r.shuffle(o); let i = o.iter().position(|x| x == right.as_ref()).unwrap(); mc(o, i as f64) }

impl Ans {
    pub fn sf(mut self, n: f64) -> Ans { self.sf = Some(n); self } pub fn dp(mut self, n: f64) -> Ans { self.dp = Some(n); self } pub fn tol(mut self, t: f64) -> Ans { self.tol = Some(t); self }
    pub fn unit(mut self, u: impl AsRef<str>) -> Ans { self.unit = u.as_ref().into(); self } pub fn pre(mut self, p: impl AsRef<str>) -> Ans { self.pre = Some(p.as_ref().into()); self } pub fn show(mut self, s: impl AsRef<str>) -> Ans { self.shown = s.as_ref().into(); self }
    pub fn vars(mut self, v: &[&str]) -> Ans { self.vars = v.iter().map(|x| x.to_string()).collect(); self } pub fn lo(mut self, x: f64) -> Ans { self.lo = x; self } pub fn hi(mut self, x: f64) -> Ans { self.hi = x; self }
    pub fn tidy(&mut self, shown: impl Fn(&str) -> String, text: impl Fn(&str) -> String) { if !self.shown.is_empty() { self.shown = shown(&self.shown); } for o in &mut self.opts { *o = text(o); } }
    pub fn plus_c(mut self) -> Ans { self.c = true; self }
    /// A general solution: any answer covering the same family is right, whatever its constants are called.
    pub fn family(mut self, k: &[&str]) -> Ans { self.fam = k.iter().map(|x| x.to_string()).collect(); self }
    fn item(&self, v: &Val) -> Ans { let mut a = num(v.clone()); a.sf = self.sf; a.dp = self.dp; a.tol = self.tol; a }
    fn exact(&self) -> bool { self.sf.is_none() && self.dp.is_none() && self.tol.is_none() }
    pub fn pre_tex(&self) -> &str { match self.kind { Kind::Set | Kind::Pt => "", _ => self.pre.as_deref().unwrap_or("") } }
    fn unit_tex(&self) -> String { if self.unit.is_empty() { String::new() } else { format!("\\text{{ {}}}", self.unit.replace("^-1", "⁻¹").replace("^-2", "⁻²").replace("^-3", "⁻³").replace("^2", "²").replace("^3", "³")) } }
    /// The answer as LaTeX.
    pub fn tex(&self) -> String {
        let pre = self.pre.clone().unwrap_or_default();
        match self.kind {
            Kind::Num => { let x = self.vals[0].get(); let s = if !self.shown.is_empty() { self.shown.clone() } else if self.exact() { match &self.vals[0] { Val::S(s) => texOf(s), Val::N(x) => nm(*x) } } else if let Some(n) = self.sf { sf(x, n) } else if let Some(n) = self.dp { dp(x, n) } else { nm(round(x, 6.0)) }; pre + &s + &self.unit_tex() }
            Kind::Expr => pre + &if self.shown.is_empty() { texOf(&self.text) } else { self.shown.clone() } + if self.c { "+c" } else { "" },
            Kind::Set => { let p = match self.pre.as_deref() { None | Some("") => "x=", Some(p) => p }; p.to_string() + &self.vals.iter().map(|v| self.item(v).tex()).collect::<Vec<_>>().join(",\\; ") + &self.unit_tex() }
            Kind::Pt => format!("{pre}\\left({}\\right)", self.vals.iter().map(|v| self.item(v).tex()).collect::<Vec<_>>().join(",\\; ")),
            Kind::Vec => pre + &ijk(&self.vals.iter().map(|v| if self.tol.is_some() { round(v.get(), 2.0) } else { v.get() }).collect::<Vec<_>>()) + &self.unit_tex(),
            Kind::Mat => format!("{pre}\\begin{{pmatrix}}{}\\end{{pmatrix}}", self.vals.chunks(self.cols).map(|r| r.iter().map(|v| self.item(v).tex()).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("\\\\")),
            Kind::Cx => pre + &if !self.shown.is_empty() { self.shown.clone() } else { self.vals.iter().map(|v| if let Val::S(s) = v { texOf(s) } else { String::new() }).collect::<Vec<_>>().join(",\\; ") },
            Kind::Eqn => { let (l, r) = self.text.split_once('=').unwrap(); texOf(l) + "=" + &texOf(r) }
            Kind::Ineq => ineq_tex(&self.text).unwrap_or_default(),
            Kind::Mc => format!("\\text{{Option {}}}", b"ABCDE"[self.right] as char),
            Kind::Written => String::new(),
        }
    }
    /// A typed entry that is marked correct.
    pub fn canon(&self) -> String {
        match self.kind {
            Kind::Num => { let x = self.vals[0].get(); match &self.vals[0] { Val::S(s) => s.clone(), _ => if let Some(n) = self.sf { sf(x, n) } else if let Some(n) = self.dp { dp(x, n) } else { js(x) } } }
            Kind::Expr => self.text.clone() + if self.c { "+c" } else { "" },
            Kind::Set => self.vals.iter().map(|v| self.item(v).canon()).collect::<Vec<_>>().join(", "), Kind::Pt => format!("({})", self.vals.iter().map(|v| self.item(v).canon()).collect::<Vec<_>>().join(", ")),
            Kind::Vec => format!("({})", self.vals.iter().map(|v| js(v.get())).collect::<Vec<_>>().join(", ")),
            Kind::Mat => self.vals.chunks(self.cols).map(|r| r.iter().map(|v| self.item(v).canon()).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; "), Kind::Cx => self.vals.iter().map(|v| if let Val::S(s) = v { s.clone() } else { String::new() }).collect::<Vec<_>>().join(", "),
            Kind::Eqn | Kind::Ineq => self.text.clone(), Kind::Mc => self.right.to_string(), Kind::Written => String::new(),
        }
    }
}

// ---------------------------------------------------------------- marking
/// Result for one part. `score` -1 means "lose one mark".
#[derive(Clone, Debug, PartialEq)]
pub struct Mark { pub ok: bool, pub score: f64, pub tag: String, pub msg: String }
fn good() -> Mark { Mark { ok: true, score: 1.0, tag: String::new(), msg: String::new() } }
fn bad(tag: &str, msg: impl Into<String>) -> Mark { Mark { ok: false, score: 0.0, tag: tag.into(), msg: msg.into() } }
fn part(score: f64, tag: &str, msg: impl Into<String>) -> Mark { Mark { ok: false, score, tag: tag.into(), msg: msg.into() } }
pub type Traps = Vec<(Val, String)>;
fn near(x: f64, v: f64, t: f64) -> bool { (x - v).abs() <= t }

/// Remove a leading "x =", "dy/dx =", "f(x) =", "P(X > 2) =" and so on.
fn strip_lhs(s: &str) -> String {
    let t = s.trim_start(); let end = match t.find(|c| c == '=' || c == '≈') { Some(e) => e, None => return s.into() };
    let l = t[..end].trim_end(); let c: Vec<char> = l.chars().collect(); if c.is_empty() { return s.into(); }
    let word = || { let a = c.iter().take_while(|x| x.is_ascii_alphabetic()).count(); if a == 0 { return false; } let mut k = a; if c.get(k) == Some(&'_') { k += 1; } c[k..].iter().all(|x| x.is_ascii_alphanumeric()) };
    if l == "θ" || l == "μ" || l == "σ" || l == "(x,y)" || word() || applied(l) || (l.starts_with('d') && l.contains("/d")) || (l.starts_with("P(") && l.ends_with(')')) { t[end..].chars().skip(1).collect::<String>().trim_start().into() } else { s.into() }
}
/// A function of something, such as f(x), g'(2), f⁻¹(x) or E(X), but not sin(x).
fn applied(l: &str) -> bool {
    let Some((n, rest)) = l.split_once('(') else { return false }; let n = n.trim().replace("^-1", "").replace("^(-1)", "").replace("⁻¹", "").replace(['\'', '′'], "");
    !n.is_empty() && n.len() < 4 && n.chars().all(|c| c.is_ascii_alphabetic()) && !["ln", "sin", "cos", "tan", "sec", "cot", "log", "exp", "abs", "sinh", "cosh", "tanh", "sech", "coth"].contains(&n.as_str()) && rest.find(')') == Some(rest.len() - 1)
}
/// Start of the name just before the equals sign at `e`, such as the x in "x = 1x = 2", if there is one.
fn name_at(c: &[char], e: usize) -> Option<usize> {
    let mut k = e; while k > 0 && c[k - 1] == ' ' { k -= 1; } let end = k; let an = |x: char| x.is_ascii_alphabetic() || "θμσ".contains(x);
    while k > 0 && (c[k - 1].is_ascii_digit() || c[k - 1] == '_') { k -= 1; } if k > 0 && an(c[k - 1]) && (k == end || c[k] == '_' || (k > 1 && !an(c[k - 2])) || k == 1) { Some(k - 1) } else { None }
}
/// Put commas between answers that were only separated by a space, a line or the next "x =".
fn separate(s: &str) -> String {
    let t = words(&s.replace(['\n', '&', '∪'], ",").replace('∨', ","), &["or", "and", "&"], ","); let c: Vec<char> = t.chars().collect(); let mut cut = vec![];
    for (i, x) in c.iter().enumerate() { if *x == '=' { if let Some(k) = name_at(&c, i) { let mut p = k; while p > 0 && c[p - 1] == ' ' { p -= 1; } if p > 0 && (c[p - 1].is_ascii_alphanumeric() || ")]}°π".contains(c[p - 1])) { cut.push(k); } } } }
    let mut o = String::new(); for (i, x) in c.iter().enumerate() { if cut.contains(&i) { o.push(','); } o.push(*x); } o
}
/// The inside of one pair of brackets that holds a list, as in "(1, 2)", "{1, 2}" or "P(1, 2)".
fn unwrap(s: &str) -> &str {
    let s = s.trim(); let Some(a) = s.find(['(', '[', '{']) else { return s }; if !s.ends_with([')', ']', '}']) || !s[..a].trim().chars().all(|c| c.is_ascii_alphabetic()) || s[..a].trim().len() > 1 { return s; }
    let (mut d, mut list) = (0, false); for (i, c) in s.char_indices() { match c { '(' | '[' | '{' => d += 1, ')' | ']' | '}' => { d -= 1; if d == 0 && i + 1 < s.len() { return s; } } ',' | ';' if d == 1 => list = true, _ => {} } } if list || s.starts_with('{') { &s[a + 1..s.len() - 1] } else { s }
}
/// The separate answers in something like "x = 1, x = 2", "(1, 2)", "{1, 2}", "1 or 2" or "x = 1 x = 2", each with its name if it has one.
fn items(s: &str) -> Vec<(String, String)> {
    let mut t = separate(s).replace(" in ", "∈").replace(':', "="); if let Some((a, b)) = t.split_once('∈') { if a.trim().chars().count() < 3 { t = b.to_string(); } }
    let t = unwrap(&t).to_string(); let u = match t.split_once('=') { Some((l, r)) if split_list(&t).len() == 1 && (l.trim().starts_with('(') || !l.contains([',', '(']) ) => unwrap(r).to_string(), _ => t.clone() }; let t = if split_list(&u).len() > 1 { u } else { t };
    split_list(&t).into_iter().map(|p| match p.split_once('=') { Some((l, r)) if !r.trim().is_empty() && strip_lhs(&p) != p => (tidy_name(l), r.trim().to_string()), Some((l, r)) if tidy_name(r).len() == 1 && r.trim().chars().all(|c| c.is_alphabetic()) => (tidy_name(r), l.trim().to_string()), _ => (String::new(), p) }).collect()
}
fn tidy_name(s: &str) -> String { s.trim().replace(['\\', '_', ' ', '{', '}'], "").replace('μ', "mu").replace('σ', "sigma").replace('θ', "theta") }
/// The names a question asks for, read from "Enter $(a, b)$". Plain coordinates are x and y.
fn names_in(ask: &str, n: usize) -> Vec<String> {
    let v: Vec<String> = ask.split("Enter").last().and_then(|t| { let a = t.find("$(")?; let b = t[a..].find(")$")?; Some(split_list(&t[a + 2..a + b]).iter().map(|x| tidy_name(x)).collect()) }).unwrap_or_default(); if ask.contains("Enter") && v.len() == n { v } else if n == 2 && !ask.contains("Enter") { vec!["x".into(), "y".into()] } else { vec![] }
}
/// Cut a closing note such as "(3 s.f.)".
fn no_note(s: &str) -> String { if let Some(i) = s.rfind('(') { let t = s[i..].to_lowercase().replace(['.', ' '], ""); if t.ends_with("sf)") || t.ends_with("dp)") { return s[..i].trim_end().into(); } } s.into() }
const UNITS: [&str; 46] = ["degrees", "radians", "seconds", "minutes", "metres", "meters", "newtons", "joules", "watts", "pounds", "pence", "hours", "years", "units", "days", "m s^-2", "m s^-1", "ms^-2", "ms^-1", "m/s^2", "m/s", "ms⁻²", "ms⁻¹", "m s⁻²", "m s⁻¹", "km/h", "km h^-1", "kmh^-1", "cm^3", "cm^2", "cm³", "cm²", "m^3", "m^2", "m³", "m²", "rad", "deg", "cm", "km", "mm", "kg", "N", "J", "m", "s"];
/// Other ways to read a typed number: the last step of "4/2 = 2", "2 1/2", "25%", "2√5 cm" and so on.
fn number_readings(s: &str, unit: &str) -> Vec<String> {
    let s = no_note(s); let s = s.trim().trim_end_matches(['.', ';', ',']).to_string(); let mut o = vec![s.clone()]; let eq: Vec<&str> = s.split(['=', '≈']).map(str::trim).filter(|x| !x.is_empty()).collect();
    if eq.len() > 1 { let v: Vec<(f64, &str)> = eq.iter().filter_map(|p| parse(&no_thousands(p)).ok().filter(|a| vars(a).is_empty()).map(|a| (ev(&a, &Env::default()), *p))).collect(); if !v.is_empty() && v.iter().all(|x| (x.0 - v[0].0).abs() <= 0.01 * v[0].0.abs().max(0.01)) { o.extend(v.iter().map(|x| x.1.to_string())); } else if let Some(l) = v.last() { o.push(l.1.into()); } }
    let list = split_list(&separate(&s)); if list.len() > 1 { let v: Vec<f64> = list.iter().filter_map(|p| read_num(p).ok()).map(|x| x.0).collect(); if v.len() == list.len() && v.iter().all(|x| near(*x, v[0], 1e-9)) { o.push(list[0].clone()); } }
    for t in o.clone() {
        let t = strip_lhs(&t); if let Some(p) = t.trim().strip_suffix('%') { if !unit.contains('%') { o.push(format!("({p})/100")); } }
        for u in std::iter::once(unit).chain(UNITS) { if u.is_empty() { continue; } if let Some(p) = t.trim().strip_suffix(u) { let p = p.trim_end(); if !p.is_empty() && !p.ends_with(|c: char| c.is_ascii_alphabetic() || c == '/') { o.push(p.into()); break; } } }
        let w: Vec<&str> = t.trim().split(' ').filter(|x| !x.is_empty()).collect(); if w.len() == 2 && w[0].trim_start_matches(['-', '−']).chars().all(|c| c.is_ascii_digit()) && w[1].split_once('/').map_or(false, |(a, b)| !a.is_empty() && !b.is_empty() && (a.to_string() + b).chars().all(|c| c.is_ascii_digit())) { let n = w[0].trim_start_matches(['-', '−']); o.push(if n.len() < w[0].len() { format!("-({n}+{})", w[1]) } else { format!("{n}+{}", w[1]) }); }
        if let Some((a, b)) = t.trim().split_once(['e', 'E']) { if !a.is_empty() && a.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') && !b.is_empty() && b.trim_start_matches(['-', '+']).chars().all(|c| c.is_ascii_digit()) { o.push(format!("{a}*10^({b})")); } }
    }
    o
}
/// How good a result is, for choosing between readings of the same answer.
fn rank(m: &Mark) -> f64 { if m.ok { 9.0 } else if m.score < 0.0 { 2.0 } else if m.score > 0.0 { 1.0 + m.score } else { match m.tag.as_str() { "syntax" => 0.0, "method" => 0.5, _ => 0.8 } } }
fn best(v: impl Iterator<Item = Res<Mark>>) -> Res<Mark> { let mut top: Option<Res<Mark>> = None; for r in v { let k = r.as_ref().map_or(-1.0, rank); if top.as_ref().map_or(true, |t| k > t.as_ref().map_or(-1.0, rank)) { let done = k >= 9.0; top = Some(r); if done { break; } } } top.unwrap_or(Err("Nothing entered".into())) }
/// Split on commas and semicolons that are not inside brackets.
pub fn split_list(s: &str) -> Vec<String> {
    let (mut o, mut d, mut cur) = (vec![], 0, String::new());
    for c in s.chars() { if "([{".contains(c) { d += 1; } if ")]}".contains(c) { d -= 1; } if (c == ',' || c == ';') && d == 0 { o.push(std::mem::take(&mut cur)); } else { cur.push(c); } }
    o.push(cur); o.iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}
/// "12,500" to "12500".
fn no_thousands(s: &str) -> String { let c: Vec<char> = s.chars().collect(); let dg = |k: usize| c.get(k).map_or(false, |x| x.is_ascii_digit()); (0..c.len()).filter(|&i| !(c[i] == ',' && i > 0 && dg(i - 1) && dg(i + 1) && dg(i + 2) && dg(i + 3) && !dg(i + 4))).map(|i| c[i]).collect() }
fn read_num(s: &str) -> Res<(f64, bool)> {
    let s = no_thousands(&strip_lhs(s));
    let first = parse(&s.replace('£', "")).and_then(|a| if vars(&a).is_empty() { Ok(a) } else { Err("This should be a number".into()) });
    let ast = match first {
        Ok(a) => a,
        Err(e) => { // tolerate trailing units, as in "12.5 m s^-1"
            let t = s.trim_start(); let c: Vec<char> = t.chars().collect(); let mut k = if c.first() == Some(&'-') { 1 } else { 0 }; let st = k;
            while k < c.len() && (c[k].is_ascii_digit() || c[k] == '.') { k += 1; } if k == st { return Err(e); }
            let mut j = k; while j < c.len() && c[j].is_whitespace() { j += 1; }
            if c.get(j) == Some(&'/') { let mut q = j + 1; while q < c.len() && c[q].is_whitespace() { q += 1; } let d0 = q; while q < c.len() && c[q].is_ascii_digit() { q += 1; } if q > d0 { k = q; j = q; while j < c.len() && c[j].is_whitespace() { j += 1; } } }
            let tail: String = c[j.min(c.len())..].iter().collect(); if !tail.starts_with(|x: char| x.is_ascii_alphabetic() || x == '°' || x == '%') || tail.contains('=') || tail.starts_with("or ") || tail.starts_with("and ") { return Err(e); }
            parse(&c[..k].iter().collect::<String>())?
        }
    };
    let c: Vec<char> = s.chars().collect(); let dec = c.windows(3).any(|w| w[0].is_ascii_digit() && w[1] == '.' && w[2].is_ascii_digit());
    Ok((ev(&ast, &Env::default()), dec))
}
fn mark_num(a: &Ans, s: &str, traps: &Traps) -> Res<Mark> { best(number_readings(s, &a.unit).iter().map(|s| num_once(a, s, traps))) }
fn num_once(a: &Ans, s: &str, traps: &Traps) -> Res<Mark> {
    let (x, dec) = read_num(s)?; let v = a.vals[0].get(); let m = v.abs();
    if !x.is_finite() { return Ok(bad("syntax", "That does not work out to a number.")); }
    let tol = if let Some(t) = a.tol { t * 1.0001 } else if let (Some(n), true) = (a.sf, m != 0.0) { 0.5 * 10f64.powf(m.log10().floor() - n + 1.0) * 1.02 } else if let Some(n) = a.dp { 0.5 * 10f64.powf(-n) * 1.02 } else { (m * 1e-7).max(1e-9) };
    if near(x, v, tol) { return Ok(good()); }
    for (w, msg) in traps { let t = w.get(); if near(x, t, (t.abs() * 0.004).max(1e-9)) { return Ok(bad("misconception", msg)); } }
    if a.exact() && dec && near(x, v, (m * 0.002).max(0.005)) { return Ok(bad("form", "Right value, but an exact answer is needed, not a rounded decimal.")); }
    if v != 0.0 {
        if near(x, -v, tol.max(1e-9)) { return Ok(bad("sign", "The size is right but the sign is wrong.")); }
        if !a.exact() && near(x, v, m * 0.02) { return Ok(bad("rounding", "Very close: this looks like rounding too early or giving too few figures.")); }
        if near(x * 2.0, v, tol * 2.0) || near(x, 2.0 * v, tol * 2.0) { return Ok(bad("factor", "You are out by a factor of 2.")); }
        if near(x, 1.0 / v, (tol / (v * v)).abs().max(1e-9)) { return Ok(bad("factor", "You have the reciprocal of the answer.")); }
        if x != 0.0 { let k = (x / v).abs().log10(); if k.abs() > 0.5 && (k - rnd(k)).abs() < 0.003 && x / v > 0.0 { return Ok(bad("units", "Right digits, wrong power of ten: check your units.")); } }
    }
    Ok(bad("method", "Not the expected value."))
}
fn mark_expr(a: &Ans, s: &str, traps: &Traps) -> Res<Mark> {
    let s = words(s.trim().trim_end_matches(['.', ';', ',']), &["constant", "const"], "c"); let mut o = vec![s.clone()]; let body = strip_lhs(&s); if body.contains('=') && body.split('=').all(|x| !x.trim().is_empty()) { o.extend(body.split('=').map(|x| x.trim().to_string())); }
    if a.vars.iter().all(|v| v.chars().all(|c| c.is_lowercase())) { for t in o.clone() { if t.contains(|c: char| c.is_ascii_uppercase()) { o.push(t.to_lowercase()); } } } best(o.iter().map(|s| expr_once(a, s, traps)))
}
/// Does a general solution cover the same functions as the expected one? Both are sampled at eight points:
/// every choice of the typed constants must be reachable, and changing them must reach everything.
fn family(a: &Ans, s: &str) -> Res<Mark> {
    let (u, rf) = (parse(&strip_lhs(s))?, parse(&a.text)?); let ks: Vec<String> = vars(&u).into_iter().filter(|v| !a.vars.contains(v)).collect(); let n = a.fam.len(); let mut r = Rng::new(5); let xs: Vec<f64> = (0..8).map(|_| a.lo + (a.hi - a.lo) * r.next()).collect();
    if ks.len() > n { return Ok(bad("syntax", format!("Use {} as the variable, with {n} arbitrary constant{}.", a.vars.join(", "), if n > 1 { "s" } else { "" }))); }
    let at = |f: &Ast, names: &[String], k: &[f64]| -> Vec<f64> { xs.iter().map(|x| { let mut e = Env::of(&[(&a.vars[0], *x)]); for (c, v) in names.iter().zip(k) { e.set(c, *v); } ev(f, &e) }).collect() };
    let less = |p: &[f64], q: &[f64]| -> Vec<f64> { p.iter().zip(q).map(|(x, y)| x - y).collect() }; let f0 = at(&rf, &a.fam, &vec![0.0; n]); let mut base: Vec<Vec<f64>> = vec![];
    let off = |mut v: Vec<f64>, base: &[Vec<f64>]| { for b in base { let d = dot(&v, b); for (x, y) in v.iter_mut().zip(b) { *x -= d * y; } } v };
    for i in 0..n { let mut k = vec![0.0; n]; k[i] = 1.0; let v = off(less(&at(&rf, &a.fam, &k), &f0), &base); let l = hyp(&v); base.push(v.iter().map(|x| x / l).collect()); }
    let own: Vec<Vec<f64>> = (0..n + 3).map(|_| { let k: Vec<f64> = ks.iter().map(|_| 0.4 + 1.7 * r.next()).collect(); at(&u, &ks, &k) }).collect(); if own.iter().flatten().any(|x| !x.is_finite()) { return Ok(bad("method", "Not the expected general solution.")); }
    let inside = |v: Vec<f64>| { let l = hyp(&v); hyp(&off(v, &base)) <= 1e-6 * (1.0 + l) }; let mut span: Vec<Vec<f64>> = vec![]; for o in &own[1..] { let v = off(less(o, &own[0]), &span); let l = hyp(&v); if l > 1e-6 * (1.0 + hyp(o)) { span.push(v.iter().map(|x| x / l).collect()); } }
    if own.iter().all(|o| inside(less(o, &f0))) { return Ok(if span.len() == n { good() } else { part(0.5, "constant", format!("Correct as far as it goes, but the general solution needs {n} arbitrary constant{}.", if n > 1 { "s" } else { "" })) }); }
    if span.len() == n && own[1..].iter().all(|o| inside(less(o, &own[0]))) { return Ok(part(0.5, "incomplete", "The complementary function is right, but the particular integral is not.")); } Ok(bad("method", "Not the expected general solution."))
}
// ---------------------------------------------------------------- matrices and complex numbers
/// The entries of a typed matrix: "1, 2; 3, 4", "[[1,2],[3,4]]", one row on each line, or a multiple such as "1/5(1, 2; 3, 4)".
fn cells_in(s: &str) -> Res<Vec<Vec<f64>>> {
    let t = s.trim(); let t = t.rsplit_once('=').map_or(t, |p| p.1).trim(); let t: String = t.replace(['\n', '\r'], ";"); let mut k = 1.0; let mut t = t.trim().to_string();
    if let Some(a) = t.find(['(', '[']) { let (head, body) = t.split_at(a); let open = |b: &str| { let mut d = 0; b.char_indices().find_map(|(i, c)| { if "([".contains(c) { d += 1; } if ")]".contains(c) { d -= 1; if d == 0 { return Some(i); } } None }) == Some(b.len() - 1) };
        if !head.contains([',', ';']) && body.contains([',', ';']) && open(body) { let h = head.trim().trim_end_matches('*'); if !h.is_empty() { k = if h == "-" { -1.0 } else { read_num(h)?.0 }; } t = body[1..body.len() - 1].into(); } }
    let t: String = t.replace(' ', " ").replace("],[", ";").replace("], [", ";").replace("),(", ";").replace("), (", ";"); let t = if t.contains(';') && !t.contains("](") { let o = t.matches(['[', '(']).count(); let c = t.matches([']', ')']).count(); if o == c && o < 2 { t.trim_matches(['[', ']']).to_string() } else { t } } else { t };
    t.split(';').map(str::trim).filter(|r| !r.is_empty()).map(|r| split_list(r.trim_matches(['[', ']'])).iter().map(|c| read_num(c).map(|x| k * x.0)).collect()).collect()
}
fn mark_mat(a: &Ans, s: &str) -> Res<Mark> {
    let (c, r) = (a.cols, a.vals.len() / a.cols); let mut g = cells_in(s)?; if g.len() == 1 && g[0].len() == r * c { g = g[0].chunks(c).map(|x| x.to_vec()).collect(); } let want: Vec<f64> = a.vals.iter().map(|v| v.get()).collect(); let tol = a.tol.unwrap_or(1e-6);
    let turned = |g: &[Vec<f64>]| r == c && g.len() == r && (0..r).all(|i| (0..c).all(|j| near(g[i][j], want[j * c + i], tol))); if g.len() != r || g.iter().any(|x| x.len() != c) { return Ok(bad("syntax", format!("Enter {r} row{} of {c}, with a semicolon between rows.", if r > 1 { "s" } else { "" }))); }
    let f: Vec<f64> = g.iter().flatten().copied().collect(); let h = f.iter().zip(&want).filter(|(x, y)| near(**x, **y, tol)).count(); if h == want.len() { return Ok(good()); } if turned(&g) { return Ok(bad("concept", "Rows and columns are swapped: this is the transpose.")); }
    if f.iter().zip(&want).all(|(x, y)| near(*x, -*y, tol)) { return Ok(bad("sign", "Every sign is reversed.")); } Ok(if h * 2 >= want.len() { part(0.5 * h as f64 / want.len() as f64, "arithmetic", format!("{h} of {} entries correct.", want.len())) } else { bad("method", "Not the expected matrix.") })
}
type C2 = (f64, f64);
fn cmul(a: C2, b: C2) -> C2 { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) }
/// The value of an expression in which i is the square root of -1.
pub fn cval(m: &Ast) -> C2 {
    match m {
        Ast::V(v) if v == "i" || v == "j" => (0.0, 1.0), Ast::Neg(a) => { let a = cval(a); (-a.0, -a.1) } Ast::Add(a, b) => { let (a, b) = (cval(a), cval(b)); (a.0 + b.0, a.1 + b.1) } Ast::Sub(a, b) => { let (a, b) = (cval(a), cval(b)); (a.0 - b.0, a.1 - b.1) } Ast::Mul(a, b) => cmul(cval(a), cval(b)),
        Ast::Div(a, b) => { let (a, b) = (cval(a), cval(b)); let d = b.0 * b.0 + b.1 * b.1; let t = cmul(a, (b.0, -b.1)); (t.0 / d, t.1 / d) }
        Ast::Pow(a, b) => { let (a, b) = (cval(a), cval(b)); if b.1 == 0.0 && is_int(b.0) && b.0.abs() < 60.0 { let mut o = (1.0, 0.0); for _ in 0..b.0.abs() as i32 { o = cmul(o, a); } if b.0 < 0.0 { let d = o.0 * o.0 + o.1 * o.1; o = (o.0 / d, -o.1 / d); } return o; } if a.1 == 0.0 && b.1 == 0.0 && a.0 >= 0.0 { return (rpow(a.0, b.0), 0.0); } let (l, t) = (a.0.hypot(a.1).ln(), a.1.atan2(a.0)); let z = cmul((l, t), b); (z.0.exp() * z.1.cos(), z.0.exp() * z.1.sin()) }
        Ast::Fun(F::Exp, a) => { let z = cval(a); (z.0.exp() * z.1.cos(), z.0.exp() * z.1.sin()) } Ast::Fun(F::Sqrt, a) => { let z = cval(a); if z.1 == 0.0 && z.0 < 0.0 { (0.0, (-z.0).sqrt()) } else if z.1 == 0.0 { (z.0.sqrt(), 0.0) } else { (f64::NAN, 0.0) } }
        Ast::Fun(f, a) => { let z = cval(a); if z.1 != 0.0 { (f64::NAN, 0.0) } else { (f.at(z.0), 0.0) } } m => (ev(m, &Env::default()), 0.0),
    }
}
fn mark_cx(a: &Ans, s: &str) -> Res<Mark> {
    let mut want: Vec<C2> = a.vals.iter().map(|v| if let Val::S(s) = v { parse(s).map(|m| cval(&m)).unwrap_or((f64::NAN, 0.0)) } else { (v.get(), 0.0) }).collect(); let n = want.len(); let tol = a.tol.unwrap_or(1e-6); let (mut hit, mut extra, mut conj) = (0, 0, false);
    let all = want.clone(); for p in separate(&s.replace("cis", "cis")).split(',').map(str::trim).filter(|p| !p.is_empty()) { let p = strip_lhs(p); let q = p.trim_start_matches(['{', '(']); let p = if q.len() < p.len() && p.matches('(').count() > p.matches(')').count() { q.to_string() } else if p.matches(')').count() > p.matches('(').count() { p.trim_end_matches(')').to_string() } else { p.trim_matches(['{', '}']).to_string() };
        let two = match pm(&p) { Some((l, r)) => vec![format!("{l}+({r})").trim_start_matches('+').to_string(), format!("{l}-({r})")], None => vec![p] };
        for q in two { let m = parse(&q)?; if let Some(v) = vars(&m).iter().find(|v| *v != "i" && *v != "j") { return Err(format!("Use i for the imaginary unit, not {v}")); } let z = cval(&m); let same = |w: &C2| near(z.0, w.0, tol) && near(z.1, w.1, tol); if let Some(k) = want.iter().position(same) { want.remove(k); hit += 1; } else if !all.iter().any(same) { extra += 1; conj |= n == 1 && near(z.0, all[0].0, tol) && near(z.1, -all[0].1, tol); } } }
    if hit == n && extra == 0 { return Ok(good()); } if hit == n { return Ok(part(0.5, "extra", "You have every answer, but also one that is not valid.")); } if hit > 0 { return Ok(part(hit as f64 / n as f64 * 0.5, "incomplete", format!("You found {hit} of the {n}."))); }
    Ok(if conj { bad("sign", "This is the conjugate: check the sign of the imaginary part.") } else { bad("method", "Not the expected value.") })
}
fn expr_once(a: &Ans, s: &str, traps: &Traps) -> Res<Mark> {
    if !a.fam.is_empty() { return family(a, s); } let ast = parse(&strip_lhs(s))?; let rf = parse(&a.text)?; let used = vars(&ast);
    let cn = ["c", "C", "k", "K"].iter().find(|c| used.contains(**c) && !a.vars.iter().any(|v| v == *c)).map(|c| c.to_string());
    for u in &used { if !a.vars.contains(u) && !(a.c && Some(u) == cn.as_ref()) { return Ok(bad("syntax", format!("Use {} as the variable{}.", a.vars.join(", "), if a.vars.len() > 1 { "s" } else { "" }))); } }
    let mut r = Rng::new(7); let pts: Vec<Env> = (0..24).map(|_| { let mut e = Env::default(); for v in &a.vars { e.set(v, a.lo + (a.hi - a.lo) * r.next()); } e }).collect();
    let same = |f: &Ast, kf: f64, g: &Ast, kg: f64| { let (mut n, mut off) = (0, None); for e in &pts { let y = kg * ev(g, e); let mut e2 = e.clone(); if let Some(c) = &cn { e2.set(c, 0.0); } let x = kf * ev(f, &e2); if !y.is_finite() { continue; } if !x.is_finite() { return false; } let d = x - y; let o = *off.get_or_insert(d); let t = 1e-6 * (1.0 + y.abs()); if if a.c { (d - o).abs() > t * 5.0 } else { d.abs() > t } { return false; } n += 1; } n > 5 };
    if same(&ast, 1.0, &rf, 1.0) { return Ok(if a.c && cn.is_none() { part(-1.0, "constant", "Correct apart from the missing constant of integration, + c.") } else { good() }); }
    for (w, msg) in traps { if let Val::S(w) = w { if same(&ast, 1.0, &parse(w)?, 1.0) { return Ok(bad("misconception", msg)); } } }
    if same(&ast, 1.0, &rf, -1.0) { return Ok(bad("sign", "Every sign is reversed.")); }
    if same(&ast, 2.0, &rf, 1.0) || same(&ast, 1.0, &rf, 2.0) { return Ok(bad("factor", "You are out by a factor of 2.")); }
    Ok(bad("method", "Not equivalent to the expected expression."))
}
/// Replace whole words, ignoring case.
fn words(s: &str, find: &[&str], with: &str) -> String {
    let c: Vec<char> = s.chars().collect(); let w = |x: Option<&char>| x.map_or(false, |x| x.is_ascii_alphanumeric() || *x == '_'); let (mut o, mut i) = (String::new(), 0);
    'a: while i < c.len() { if i == 0 || !w(c.get(i - 1)) { for f in find { let n = f.len(); if i + n <= c.len() && c[i..i + n].iter().collect::<String>().to_lowercase() == *f && !w(c.get(i + n)) { o.push_str(with); i += n; continue 'a; } } } o.push(c[i]); i += 1; }
    o
}
fn pm(p: &str) -> Option<(String, String)> { for k in ["±", "+-", "+/-"] { if let Some((a, b)) = p.split_once(k) { return Some((a.into(), b.into())); } } None }
fn mark_set(a: &Ans, s: &str) -> Res<Mark> {
    let parts: Vec<String> = items(s).iter().flat_map(|(_, p)| match pm(p) { Some((l, r)) => { let l = strip_lhs(&l); vec![format!("{l}+({r})").trim_start_matches('+').to_string(), format!("{l}-({r})")] } None => vec![p.clone()] }).collect(); if parts.is_empty() { return Err("Nothing entered".into()); }
    let all: Vec<Ans> = a.vals.iter().map(|v| { let mut i = a.item(v); i.unit = a.unit.clone(); i }).collect(); let mut left = all.clone(); let (n, mut hit, mut extra, mut form) = (left.len(), 0, 0, false);
    for p in &parts { let rs = left.iter().map(|it| mark_num(it, p, &vec![])).collect::<Res<Vec<_>>>()?; if let Some(k) = rs.iter().position(|r| r.ok) { left.remove(k); hit += 1; } else if all.iter().any(|it| mark_num(it, p, &vec![]).map_or(false, |r| r.ok)) { /* the same solution written twice */ } else { read_num(p).or_else(|e| number_readings(p, &a.unit).iter().find_map(|q| read_num(q).ok()).ok_or(e))?; extra += 1; form |= rs.iter().any(|r| r.tag == "form"); } }
    if hit == n && extra == 0 { return Ok(good()); }
    if hit == n { return Ok(part(0.5, "extra", "You have every solution, but also one that is not valid.")); }
    if hit > 0 { return Ok(part(hit as f64 / n as f64 * 0.5, "incomplete", format!("You found {hit} of the {n} solutions."))); }
    Ok(if form { bad("form", "Right values, but exact answers are needed.") } else { bad("method", "None of these match the expected solutions.") })
}
fn mark_tuple(a: &Ans, s: &str, names: &[String]) -> Res<Mark> {
    let n = a.vals.len();
    if a.kind == Kind::Pt {
        let mut it = items(s); if it.len() != n { return Ok(bad("syntax", format!("Enter {n} values, such as {}.", if names.len() == n && names.iter().all(|x| x.chars().count() < 4 && !x.contains('(')) { names.iter().map(|x| format!("{x} = …")).collect::<Vec<_>>().join(", ") } else { "(1, 2)".into() }))); }
        let same = |a: &str, b: &str| a == b || a.to_lowercase() == b.to_lowercase(); let named = it.iter().all(|x| !x.0.is_empty());
        // "y = 3, x = 2" is the same answer as (2, 3)
        if named && names.len() == n && names.iter().all(|w| it.iter().filter(|x| same(&x.0, w)).count() == 1) { let v = names.iter().map(|w| it.iter().find(|x| same(&x.0, w)).unwrap().clone()).collect(); it = v; }
        let go = |it: &[(String, String)]| -> Res<Mark> { let rs = a.vals.iter().zip(it).map(|(v, p)| mark_num(&a.item(v), &p.1, &vec![])).collect::<Res<Vec<_>>>()?; let h = rs.iter().filter(|r| r.ok).count(); if h == n { return Ok(good()); } let f = rs.iter().find(|r| !r.ok).unwrap(); Ok(if h > 0 { part(h as f64 / n as f64 * 0.5, &f.tag, format!("{h} of {n} values correct. {}", f.msg)) } else { f.clone() }) };
        let r = go(&it)?; if !r.ok && named && it.iter().all(|x| x.0 == it[0].0) { it.reverse(); let q = go(&it)?; if q.ok { return Ok(q); } } return Ok(r);
    }
    let inner = strip_lhs(s.trim()).trim().replace(['<', '⟨'], "(").replace(['>', '⟩'], ")").replace('\n', ","); let got: Vec<f64>;
    if a.kind == Kind::Vec && inner.contains(|c| "ijk".contains(c)) && !inner.contains(',') {
        let ast = parse(&inner)?; if vars(&ast).iter().any(|v| !["i", "j", "k"].contains(&v.as_str())) { return Err("Use i, j and k".into()); }
        let at = |k: &str| { let mut e = Env::of(&[("i", 0.0), ("j", 0.0), ("k", 0.0)]); if !k.is_empty() { e.set(k, 1.0); } ev(&ast, &e) }; let o = at(""); got = ["i", "j", "k"][..n].iter().map(|c| at(c) - o).collect();
    } else {
        let b = inner.len() > 1 && inner.starts_with(|c| c == '(' || c == '[') && inner.ends_with(|c| c == ')' || c == ']'); let parts = split_list(if b { &inner[1..inner.len() - 1] } else { &inner });
        if parts.len() != n { return Ok(bad("syntax", format!("Enter {n} values separated by commas."))); }
        got = parts.iter().zip(['i', 'j', 'k']).map(|(p, u)| read_num(p.trim_end_matches(u)).map(|x| x.0)).collect::<Res<_>>()?;
    }
    let tol = a.tol.unwrap_or(1e-6); let all = |k: f64| got.iter().zip(&a.vals).all(|(g, v)| near(*g, k * v.get(), tol));
    Ok(if all(1.0) { good() } else if all(-1.0) { bad("sign", "The vector is reversed: check which way round you subtracted.") } else { bad("method", "Not the expected vector.") })
}
fn eqn_fn(s: &str) -> Res<(Ast, Ast)> { let p: Vec<&str> = s.split('=').collect(); if p.len() != 2 { return Err("Enter an equation with one = sign".into()); } let (l, r) = (parse(p[0])?, parse(p[1])?); if vars(&l).iter().chain(&vars(&r)).any(|v| v != "x" && v != "y") { return Err("Use only x and y".into()); } Ok((l, r)) }
fn mark_eqn(a: &Ans, s: &str) -> Res<Mark> {
    let mut s = s.trim().trim_end_matches(['.', ';', ',']).replace("f(x)", "y").replace("g(x)", "y"); if s.contains(['X', 'Y']) { s = s.to_lowercase(); }
    let (f, g) = (eqn_fn(&s)?, eqn_fn(&a.text)?); let mut r = Rng::new(11); let mut k = None; let mut same = true; let at = |h: &(Ast, Ast), x: f64, y: f64| { let e = Env::of(&[("x", x), ("y", y)]); ev(&h.0, &e) - ev(&h.1, &e) };
    for _ in 0..20 { let (x, y) = (r.next() * 14.0 - 7.0, r.next() * 14.0 - 7.0); let (u, v) = (at(&f, x, y), at(&g, x, y)); if v.abs() < 1e-3 { continue; } let q = u / v; let k0: f64 = *k.get_or_insert(q); if !q.is_finite() || q.abs() < 1e-9 || (q - k0).abs() > 1e-6 * (1.0 + k0.abs()) { same = false; break; } }
    if same { return Ok(good()); }
    // Not a multiple of it, as with (y - 5)/(x - 2) = 2, so compare the curves: each must pass through the other's points.
    let on = |h: &(Ast, Ast), p: &(f64, f64)| { let near = [(0.01, 0.0), (0.0, 0.01), (-0.01, 0.007)].iter().map(|d| at(h, p.0 + d.0, p.1 + d.1).abs()).fold(0.0, f64::max); let v = at(h, p.0, p.1).abs(); near.is_finite() && near > 0.0 && v <= 1e-5 * near };
    let mut hits = |h: &(Ast, Ast), through: &[(f64, f64)]| { let mut o = vec![]; for i in 0..80 { let (cx, cy) = if through.is_empty() { (r.next() * 24.0 - 12.0, r.next() * 24.0 - 12.0) } else { let p = through[i % through.len()]; (p.0 + r.next() - 0.5, p.1 + r.next() - 0.5) }; let d = r.next() * 3.14159; let (dx, dy) = (d.cos(), d.sin()); let z = |t: f64| at(h, cx + t * dx, cy + t * dy); let mut t0 = -25.0; let mut v0 = z(t0);
        while t0 < 25.0 { let t1 = t0 + 0.217; let v1 = z(t1); if v0.is_finite() && v1.is_finite() && (v0 < 0.0) != (v1 < 0.0) { let (mut a, mut b) = (t0, t1); for _ in 0..55 { let m = (a + b) / 2.0; if (z(m) < 0.0) == (v0 < 0.0) { a = m; } else { b = m; } } let m = (a + b) / 2.0; if z(m).abs() <= 1e-6 * (v0.abs() + v1.abs()) { o.push((cx + m * dx, cy + m * dy)); } } t0 = t1; v0 = v1; } } o };
    let want = hits(&g, &[]); if want.len() >= 8 && want.iter().all(|p| on(&f, p)) { let have = hits(&f, &want); if have.len() >= 8 && have.iter().all(|p| on(&g, p)) { return Ok(good()); } }
    Ok(bad("method", "Not equivalent to the expected equation."))
}
/// Split at comparison signs, keeping them.
fn rel_split(s: &str) -> Vec<String> {
    let s = s.replace('≤', "<=").replace('≥', ">=").replace("=<", "<=").replace("=>", ">="); let c: Vec<char> = s.chars().collect(); let (mut o, mut cur, mut i) = (vec![], String::new(), 0);
    while i < c.len() { if c[i] == '<' || c[i] == '>' { o.push(std::mem::take(&mut cur)); let mut t = c[i].to_string(); if c.get(i + 1) == Some(&'=') { t.push('='); i += 1; } o.push(t); } else { cur.push(c[i]); } i += 1; } o.push(cur); o
}
type Chain = (Vec<Ast>, Vec<String>);
fn ineq_fn(s: &str, v: &str) -> Res<Vec<Vec<Chain>>> {
    words(s, &["or"], "∪").replace(',', "∪").split('∪').map(|p| words(p, &["and"], "&").split('&').filter(|q| !q.is_empty()).map(|q| {
        let b = rel_split(q); if b.len() < 3 { return Err(format!("Write an inequality such as {v} < 2 or {v} > 5")); }
        let es = b.iter().step_by(2).map(|x| parse(x)).collect::<Res<Vec<_>>>()?; if es.iter().any(|e| vars(e).iter().any(|u| u != v)) { return Err(format!("Use {v} as the variable")); }
        Ok((es, b.iter().skip(1).step_by(2).cloned().collect()))
    }).collect()).collect()
}
fn holds(f: &[Vec<Chain>], v: &str, x: f64) -> bool {
    let e = Env::of(&[(v, x)]);
    f.iter().any(|ands| ands.iter().all(|(es, ops)| ops.iter().enumerate().all(|(i, o)| { let (l, r) = (ev(&es[i], &e), ev(&es[i + 1], &e)); let q = (l - r).abs() < 1e-9; match o.as_str() { "<" => l < r && !q, ">" => l > r && !q, "<=" => l < r || q, _ => l > r || q } })))
}
/// Set and interval notation written as inequalities: "{x : x < 2}", "x ∈ (2, 5)", "(-∞, 2] ∪ [5, ∞)".
fn plain_ineq(s: &str, v: &str) -> String {
    let mut t = s.trim().trim_end_matches(['.', ';']).to_string(); for f in ["fg(x)", "gf(x)", "f^-1(x)", "f^(-1)(x)", "g^-1(x)", "f⁻¹(x)", "f(x)", "g(x)", "h(x)"] { t = t.replace(f, v); } for r in ["x∈ℝ", "x ∈ ℝ", "x∈R", "x ∈ R"] { t = t.replace(r, ""); } if v == "y" { t = words(&t, &["f", "g"], "y"); } if !t.contains(v) && t.contains(&v.to_uppercase()) { t = t.replace(&v.to_uppercase(), v); }
    let t = t.trim().trim_matches(',').replace("infinity", "∞").replace("inf", "∞").replace('∩', "&").replace('∨', "∪").replace('∧', "&"); words(&words(&t, &["or", "u"], "∪"), &["and"], "&").split('∪').map(|w| w.split('&').map(|p| {
        let p = p.trim(); let q = p.strip_prefix('{').and_then(|x| x.strip_suffix('}')).unwrap_or(p); let q = match q.split_once([':', '|']) { Some((a, b)) if a.trim() == v => b.trim(), _ => q.trim() };
        let i = q.strip_prefix(v).map(str::trim_start).and_then(|x| x.strip_prefix('∈')).unwrap_or(q).trim(); let (l, r) = (i.chars().next().unwrap_or(' '), i.chars().last().unwrap_or(' ')); let parts = if i.chars().count() > 2 && "([".contains(l) && ")]".contains(r) && !i.contains(['<', '>', '≤', '≥']) { split_list(&i[1..i.len() - 1]) } else { vec![] }; if parts.len() != 2 { return q.to_string(); }
        let lo = if parts[0].contains('∞') { String::new() } else { format!("{}{}", parts[0], if l == '[' { "<=" } else { "<" }) }; let hi = if parts[1].contains('∞') { String::new() } else { format!("{}{}", if r == ']' { "<=" } else { "<" }, parts[1]) }; format!("{lo}{v}{hi}")
    }).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("∪")
}
fn mark_ineq(a: &Ans, s: &str) -> Res<Mark> { let s = plain_ineq(s, &a.vars[0]); let both = s.replace(',', "&"); best([s.clone(), both].iter().take(if s.contains(',') { 2 } else { 1 }).map(|s| ineq_once(a, s))) }
fn ineq_once(a: &Ans, s: &str) -> Res<Mark> {
    let v = &a.vars[0]; let (f, g) = (ineq_fn(s, v)?, ineq_fn(&a.text, v)?); let no = Env::default();
    let bounds = |h: &Vec<Vec<Chain>>| h.iter().flatten().flat_map(|c| c.0.iter()).filter(|e| !vars(e).contains(v)).map(|e| ev(e, &no)).filter(|x| x.is_finite()).collect::<Vec<f64>>();
    let b = bounds(&g); let mut pts: Vec<f64> = b.iter().chain(&bounds(&f)).flat_map(|x| [x - 1e-4, x + 1e-4]).collect(); let mut x = -60.0; while x <= 60.0 { pts.push(x); x += 0.37; } pts.extend([-1e5, 1e5]);
    let open = pts.iter().all(|&x| holds(&f, v, x) == holds(&g, v, x));
    if open && b.iter().all(|&x| holds(&f, v, x) == holds(&g, v, x)) { return Ok(good()); }
    if open { return Ok(part(-1.0, "strict", "Right region, but check strict (<) against inclusive (≤).")); }
    Ok(if pts.iter().all(|&x| holds(&f, v, x) != holds(&g, v, x)) { bad("sign", "You have the opposite region: test a value to see which side works.") } else { bad("method", "Not the expected set of values.") })
}
/// Mark one typed answer.
#[cfg(test)]
pub fn mark(a: &Ans, input: &str, traps: &Traps) -> Mark { mark_for(a, input, traps, "") }
/// Mark one typed answer to the question `ask`, which names the values it wants.
pub fn mark_for(a: &Ans, input: &str, traps: &Traps, ask: &str) -> Mark {
    let s = input.trim(); if s.is_empty() { return bad("blank", "No answer given."); }
    let r = match a.kind {
        Kind::Mc => Ok(if s == a.right.to_string() { good() } else { bad("concept", "That option is not correct.") }),
        Kind::Written => Ok(bad("self", "Check this one against the mark scheme.")),
        Kind::Num => mark_num(a, s, traps), Kind::Expr => mark_expr(a, s, traps), Kind::Set => mark_set(a, s), Kind::Eqn => mark_eqn(a, s), Kind::Ineq => mark_ineq(a, s), Kind::Vec => mark_tuple(a, s, &[]), Kind::Mat => mark_mat(a, s), Kind::Cx => mark_cx(a, s),
        Kind::Pt => mark_tuple(a, s, &names_in(ask, a.vals.len())).map(|r| { if !r.ok { for (w, msg) in traps { if let Val::S(w) = w { let p = pt(split_list(w.trim_start_matches('(').strip_suffix(')').unwrap_or(w)).into_iter().map(Val::S).collect()); if mark_tuple(&p, s, &[]).map_or(false, |m| m.ok) { return Mark { tag: "misconception".into(), msg: msg.clone(), ..r }; } } } } r }),
    };
    r.unwrap_or_else(|e| bad("syntax", e + "."))
}
pub fn marks_for(r: &Mark, m: f64) -> f64 { if r.ok { m } else if r.score == -1.0 { (m - 1.0).max(0.0) } else { (m * r.score).floor() } }

// ---------------------------------------------------------------- live preview
fn rel_tex(p: &str) -> Res<String> { rel_split(p).iter().map(|x| Ok(match x.as_str() { "<=" => "\\le ".into(), ">=" => "\\ge ".into(), "<" | ">" => format!("{x} "), x if x.trim().is_empty() => String::new(), x => tex(&parse(x)?) })).collect() }
fn ineq_tex(s: &str) -> Res<String> { words(&words(s, &["or"], "∪"), &["and"], "&").split_inclusive(|c| c == '∪' || c == '&').map(|p| { let (b, t) = if let Some(b) = p.strip_suffix('∪') { (b, "\\text{ or }") } else if let Some(b) = p.strip_suffix('&') { (b, "\\text{ and }") } else { (p, "") }; Ok(rel_tex(b)? + t) }).collect() }
/// LaTeX for whatever has been typed so far, or why it cannot be read.
pub fn preview(a: &Ans, s: &str) -> Res<String> {
    let s = s.trim(); if s.is_empty() { return Ok(String::new()); }
    let side = |x: &str| if x.trim().is_empty() { Ok(String::new()) } else { parse(x).map(|a| tex(&a)) };
    match a.kind {
        Kind::Eqn => Ok(s.split('=').map(side).collect::<Res<Vec<_>>>()?.join("=")), Kind::Ineq => ineq_tex(s),
        Kind::Mat => { let t = s.rsplit_once('=').map_or(s, |p| p.1).replace('\n', ";"); let (h, b) = match t.find(['(', '[']) { Some(i) if t.trim().ends_with([')', ']']) && t[i..].contains([',', ';']) && !t[..i].contains([',', ';']) => (t[..i].trim().to_string(), t.trim()[i + 1..t.trim().len() - 1].to_string()), _ => (String::new(), t) }; let rows = b.replace("],[", ";").split(';').map(|r| Ok(split_list(r.trim_matches(['[', ']'])).iter().map(|c| side(c)).collect::<Res<Vec<_>>>()?.join("&"))).collect::<Res<Vec<_>>>()?; Ok(format!("{}\\begin{{pmatrix}}{}\\end{{pmatrix}}", side(h.trim_end_matches('*')).unwrap_or(h), rows.join("\\\\"))) }
        Kind::Pt if items(s).iter().all(|x| !x.0.is_empty()) => Ok(split_list(unwrap(&separate(s))).iter().map(|p| Ok(p.split('=').map(side).collect::<Res<Vec<_>>>()?.join("="))).collect::<Res<Vec<_>>>()?.join(",\\; ")),
        _ => { let t = separate(s); Ok(split_list(unwrap(&t)).iter().map(|p| { let q = strip_lhs(p); Ok(q.replace("+/-", "±").split('±').map(side).collect::<Res<Vec<_>>>()?.join("\\pm ")) }).collect::<Res<Vec<_>>>()?.join(",\\; ")) }
    }
}
/// A line of working: turn whatever is readable as maths into LaTeX, and leave the rest as words.
pub fn working_tex(line: &str) -> Option<String> {
    let mut t = line.trim(); let mut o = String::new();
    while let Some((w, rest)) = t.split_once(' ') { let k = w.trim_end_matches([',', ':']).to_lowercase(); if rest.trim().is_empty() || !["so", "hence", "therefore", "thus", "then", "when", "if", "at", "let", "since", "and", "but", "or", "as", "now", "also", "using", "because", "where"].contains(&k.as_str()) { break; } o.push_str(&format!("\\text{{{w} }}")); t = rest.trim_start(); }
    let wordy = |s: &str| s.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w.len() > 3 && !["sqrt", "cosec", "arcsin", "arccos", "arctan", "theta", "sinh", "cosh", "tanh", "sech", "coth", "cosech", "arsinh", "arcosh", "artanh"].contains(&w.to_lowercase().as_str())); let maths = |s: &str| s.contains(|c: char| "=<>+-*/^()≤≥".contains(c) || c.is_ascii_digit()); if !maths(t) { return None; }
    let t = t.replace("=>", "⇒").replace("<=", "≤").replace(">=", "≥"); let mut read = false;
    for (i, p) in t.split('⇒').enumerate() { if i > 0 { o.push_str("\\Rightarrow "); } for (j, q) in p.split('=').enumerate() {
        if j > 0 { o.push('='); } if wordy(q) { if maths(q) { return None; } o.push_str(&format!("\\text{{{}}}", q.trim())); continue; } // a name, as in "gradient = 2"
        read |= !q.trim().is_empty(); o.push_str(&match integral(q).or_else(|| chance(q)) { Some(t) => t, None => ineq_tex(q).ok()? });
    } } if read { Some(o) } else { None }
}
/// "P(X <= 3)" in working. The whole side must be one probability.
fn chance(s: &str) -> Option<String> { let b = s.trim().strip_prefix("P(")?.strip_suffix(')')?; if b.contains(['(', ')']) { return None; } let f = |x: &str| ineq_tex(x).ok(); Some(format!("P({})", match b.split_once('|') { Some((a, c)) => format!("{}|{}", f(a)?, f(c)?), None => f(b)? })) }
/// "int(x^2, x)" or "int(x^2, x, 0, 3)" in working, set as an integral.
fn integral(s: &str) -> Option<String> {
    let a = split_list(s.trim().strip_prefix("int(")?.strip_suffix(')')?); let f = |i: usize| parse(a.get(i)?.trim()).ok().map(|t| tex(&t)); let lim = if a.len() == 4 { format!("_{{{}}}^{{{}}}", f(2)?, f(3)?) } else if a.len() == 2 { String::new() } else { return None };
    let body = f(0)?; let v = f(1)?; Some(format!("\\int{lim} {}\\,d{v}", if a[0].trim().trim_start_matches('-').contains(['+', '-']) { format!("({body})") } else { body }))
}