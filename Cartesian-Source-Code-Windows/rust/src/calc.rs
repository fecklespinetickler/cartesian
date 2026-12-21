//! The calculator: calculations, tables, equations, matrices and distributions, and how numbers are written.
//! It works with numbers only, like the calculators allowed in the exam: it finds values, and never
//! rearranges, expands or factorises anything. Graphs are in graph.rs.
use crate::expr::*;
use crate::json::J;
use crate::maths::*;
use crate::mathml::mathml;
use std::f64::consts::PI;
use std::fmt::Write;

// ---------------------------------------------------------------- writing numbers
pub fn neat(x: f64, n: f64) -> String { nm(round(x, n)).replace('-', "−") }
pub fn fmt_num(v: f64) -> String { if !v.is_finite() { return "undefined".into(); } let a = v.abs(); if a != 0.0 && (a >= 1e12 || a < 1e-6) { let e = a.log10().floor(); let m = prec_num(v / 10f64.powf(e), 10.0); let (m, e) = if m.abs() >= 10.0 { (m / 10.0, e + 1.0) } else { (m, e) }; return format!("{} × 10<sup>{}</sup>", js(m), js(e)).replace('-', "−"); } nm(v).replace('-', "−") }
/// v as a fraction with a bottom no bigger than `top`.
fn fraction(v: f64, top: f64, tol: f64) -> Option<(f64, f64)> {
    if !v.is_finite() || v.abs() > 1e9 { return None; } let t = tol * v.abs().max(1.0); let (mut h, mut k, mut h0, mut k0, mut x) = (v.floor(), 1.0, 1.0, 0.0, v);
    for _ in 0..24 { if (h / k - v).abs() <= t { return Some((h, k)); } let f = x - x.floor(); if f < 1e-12 { return None; } x = 1.0 / f; let a = x.floor(); (h, h0) = (a * h + h0, h); (k, k0) = (a * k + k0, k); if k > top { return None; } } None
}
/// (a + b√n)/c in LaTeX, in its lowest terms.
fn surds(a: f64, b: f64, n: f64, c: f64) -> String {
    let [k, n] = surd(n); let b = b * k; if b == 0.0 || n == 0.0 { return fr(a, c); } if n == 1.0 { return fr(a + b, c); } let g = gcd(gcd(a, b), c) * sgn(c); let (a, b, c) = (a / g, b / g, c / g); let r = format!("{}\\sqrt{{{}}}", if b.abs() == 1.0 { String::new() } else { js(b.abs()) }, js(n));
    if a == 0.0 { let s = if b < 0.0 { "-" } else { "" }; return if c == 1.0 { s.to_string() + &r } else { format!("{s}\\frac{{{r}}}{{{}}}", js(c)) }; } let t = format!("{}{}{r}", js(a), if b < 0.0 { "-" } else { "+" }); if c == 1.0 { t } else { format!("\\frac{{{t}}}{{{}}}", js(c)) }
}
/// A value that is really a fraction, a surd or a multiple of π, written that way. None for whole numbers and for anything else.
pub fn exact(v: f64, tol: f64) -> Option<String> {
    if !v.is_finite() || v.abs() > 1e6 || is_int(v) || v.abs() < 1e-9 { return None; }
    if let Some((n, d)) = fraction(v, 99_999.0, tol.min(4e-15)).or_else(|| fraction(v, 999.0, tol)) { return if d > 1.0 { Some(fr(n, d)) } else { None }; }
    if let Some((n, d)) = fraction(v / PI, 360.0, tol) { return Some(pit(n, d)); }
    if let Some((n, d)) = fraction(v * v, 400.0, tol * 4.0) { if n * d < 1e6 { return Some(surds(0.0, sgn(v), n * d, d)); } }
    for c in 1..=12 { let x = v * c as f64; for n in [2.0f64, 3.0, 5.0, 6.0, 7.0, 10.0, 11.0, 13.0, 14.0, 15.0, 17.0, 19.0, 21.0, 22.0, 23.0, 26.0, 29.0, 33.0, 37.0, 41.0] { for b in 1..=8 { for s in [1.0, -1.0] { let b = b as f64 * s; let a = x - b * n.sqrt(); if a.abs() < 200.0 && (a - rnd(a)).abs() < tol * 4.0 && rnd(a) != 0.0 { return Some(surds(rnd(a), b, n, c as f64)); } } } } } None
}
/// A value as the screen shows it: `h` exactly when there is a neat way to write it, and `t` as a decimal.
fn value(v: f64, tol: f64) -> J { let v = if v.abs() < 1e-14 { 0.0 } else { v }; let h = exact(v, tol).map(|t| mathml(&t)).unwrap_or_default(); let t = fmt_num(if tol > 1e-12 { prec_num(v, 11.0) } else { v }); let cut = h.is_empty() || fraction(v, 99_999.0, 4e-15).map_or(false, |(_, d)| { let mut d = d; for p in [2.0, 5.0] { while d % p == 0.0 { d /= p; } } d == 1.0 }); obj! { "h" => h, "q" => if cut { "=" } else { "≈" }, "t" => t, "v" => v } }
const FINE: f64 = 2e-13;
const ROUGH: f64 = 1e-11;

// ---------------------------------------------------------------- reading a calculation
/// Integrals, sums, products and gradients hold a calculation of their own, with a letter that runs.
#[derive(Clone, Copy, PartialEq)]
enum Big { Int, Sum, Prod, Grad }
const BIGS: [(&str, Big); 4] = [("int", Big::Int), ("sum", Big::Sum), ("prod", Big::Prod), ("deriv", Big::Grad)];
/// A calculation ready to work out. Each big part stands in it as a private letter.
pub struct Calc { ast: Ast, bigs: Vec<(String, Big, Calc, String, Vec<Calc>)> }
/// "1.5e-3" as a calculator would write it, without touching "2e" or "3e^x".
fn powers_of_ten(s: &str) -> String {
    let c: Vec<char> = s.chars().collect(); let (mut o, mut i) = (String::new(), 0);
    while i < c.len() { if (c[i] == 'e' || c[i] == 'E') && i > 0 && (c[i - 1].is_ascii_digit() || c[i - 1] == '.') { let mut k = i + 1; if matches!(c.get(k), Some('+' | '-')) { k += 1; } let st = k; while c.get(k).map_or(false, |d| d.is_ascii_digit()) { k += 1; } if k > st && !c.get(k).map_or(false, |d| d.is_ascii_lowercase() || *d == '(' || *d == '.') && (c[i] == 'E' || st == i + 1 || c[i + 1] == '-') { let _ = write!(o, "*10^({})", c[i + 1..k].iter().collect::<String>().trim_start_matches('+')); i = k; continue; } } o.push(c[i]); i += 1; } o
}
/// How many terms and points one request may work out in all, however its sums and integrals are nested. About a second's worth.
const STEPS: u32 = 3_000_000;
thread_local! { static LEFT: std::cell::Cell<u32> = const { std::cell::Cell::new(STEPS) }; }
fn step() -> bool { LEFT.with(|l| { let n = l.get(); l.set(n.saturating_sub(1)); n > 0 }) }
/// Did it run out? Then the values found are not to be trusted.
fn in_time() -> Res<()> { if LEFT.with(|l| l.get()) > 0 { Ok(()) } else { Err("That would take too long to work out. Use smaller limits".into()) } }
fn afresh() { LEFT.with(|l| l.set(STEPS)); }
impl Calc {
    pub fn read(s: &str) -> Res<Calc> { if s.len() > 2000 { return Err("That is too long to work out".into()); } Calc::scan(&powers_of_ten(s), &mut 0, 0) }
    fn scan(s: &str, n: &mut u32, deep: u32) -> Res<Calc> {
        if deep > 6 { return Err("That is too deep to work out".into()); } let c: Vec<char> = s.chars().collect(); let (mut o, mut bigs, mut i) = (String::new(), vec![], 0); let mut open = 0i32;
        'next: while i < c.len() {
            if c[i].is_ascii_lowercase() && (i == 0 || !c[i - 1].is_ascii_alphabetic()) { for (w, k) in BIGS { let l = w.len(); if c[i..].iter().take(l).collect::<String>() != w || c.get(i + l) != Some(&'(') { continue; }
                let (mut d, mut j, mut f) = (0, i + l, vec![String::new()]); while j < c.len() { let x = c[j]; if x == '(' { d += 1; if d == 1 { j += 1; continue; } } if x == ')' { d -= 1; if d == 0 { break; } } if x == ',' && d == 1 { f.push(String::new()); } else { f.last_mut().unwrap().push(x); } j += 1; }
                let need = if k == Big::Grad { 3 } else { 4 }; if f.len() < need || f.iter().take(need).any(|x| x.trim().is_empty()) { return Err(match k { Big::Int => "The integral needs both limits", Big::Grad => "The gradient needs a value of x", _ => "Fill in every box" }.into()); }
                let v = f[1].trim().to_string(); if v.chars().count() != 1 || !v.chars().all(|x| x.is_ascii_alphabetic()) || v == "e" { return Err("Use one letter there".into()); } *n += 1; let name = char::from_u32(0xE000 + *n % 200).unwrap().to_string(); let rest = f[2..need].iter().map(|x| Calc::scan(x, n, deep + 1)).collect::<Res<Vec<_>>>()?; bigs.push((name.clone(), k, Calc::scan(&f[0], n, deep + 1)?, v, rest)); o.push('('); o += &name; o.push(')'); i = j + 1; continue 'next; } }
            if c[i] == '(' { open += 1; } if c[i] == ')' { open -= 1; } o.push(c[i]); i += 1;
        }
        for _ in 0..open.max(0) { o.push(')'); } // a bracket left open at the end closes itself, as on any calculator
        Ok(Calc { ast: parse(&o)?, bigs })
    }
    /// Letters with no value yet.
    pub fn letters(&self) -> Vec<String> { let mut v: Vec<String> = vars(&self.ast).into_iter().filter(|x| !x.chars().all(|c| c as u32 >= 0xE000)).collect(); for b in &self.bigs { v.extend(b.2.letters().into_iter().filter(|x| *x != b.3)); for r in &b.4 { v.extend(r.letters()); } } v.sort(); v.dedup(); v }
    fn rough(&self) -> bool { self.bigs.iter().any(|b| matches!(b.1, Big::Int | Big::Grad)) }
    pub fn at(&self, env: &Env) -> f64 {
        if self.bigs.is_empty() { return ev(&self.ast, env); } let mut w = env.clone();
        for (name, k, f, v, r) in &self.bigs {
            let a = r[0].at(env); let g = |x: f64| { if !step() { return f64::NAN; } let mut e = env.clone(); e.set(v, x); f.at(&e) };
            let y = match k { Big::Grad => gradient(&g, a), Big::Int => { let b = r[1].at(env); if !a.is_finite() || !b.is_finite() { f64::NAN } else { area(&g, a, b).unwrap_or(f64::NAN) } } _ => { let b = r[1].at(env); if !is_int(a) || !is_int(b) || b - a > 2e5 { f64::NAN } else { let mut i = a; let mut s = if *k == Big::Sum { 0.0 } else { 1.0 }; while i <= b { if *k == Big::Sum { s += g(i) } else { s *= g(i) } i += 1.0; } s } } }; w.set(name, y);
        } ev(&self.ast, &w)
    }
}
/// The gradient at a point, checked from both sides so that corners and breaks have none.
fn gradient(f: &dyn Fn(f64) -> f64, x: f64) -> f64 { let s = x.abs().max(1.0); let d = |h: f64| (8.0 * (f(x + h) - f(x - h)) - (f(x + 2.0 * h) - f(x - 2.0 * h))) / (12.0 * h); let (a, b) = (d(1e-3 * s), d(5e-4 * s)); let y = b + (b - a) / 15.0; let h = 1e-5 * s; let (l, r) = ((f(x) - f(x - h)) / h, (f(x + h) - f(x)) / h); if !y.is_finite() || (l - r).abs() > 1e-2 * (1.0 + y.abs()) { f64::NAN } else { y } }
const NODE: [f64; 8] = [0.991455371120812639206854697526329, 0.949107912342758524526189684047851, 0.864864423359769072789712788640926, 0.741531185599394439863864773280788, 0.586087235467691130294144691693013, 0.405845151377397166906606412076961, 0.207784955007898467600689403773245, 0.0];
const WK: [f64; 8] = [0.022935322010529224963732008058970, 0.063092092629978553290700663189204, 0.104790010322250183839876322541518, 0.140653259715525918745189590510238, 0.169004726639267902826583426598550, 0.190350578064785409913256402421014, 0.204432940075298892414161999234649, 0.209482141084727828012999174891714];
const WG: [f64; 4] = [0.129484966168869693270611432679082, 0.279705391489276667901467771423780, 0.381830050505118944950369775488975, 0.417959183673469387755102040816327];
/// The integral from a to b, halving wherever it is not yet accurate. None if it does not settle.
pub fn area(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Option<f64> {
    let rule = |a: f64, b: f64| { let (m, h) = ((a + b) / 2.0, (b - a) / 2.0); let (mut k, mut g) = (0.0, 0.0); for i in 0..8 { let y = if i == 7 { f(m) } else { f(m - h * NODE[i]) + f(m + h * NODE[i]) }; k += WK[i] * y; if i % 2 == 1 { g += WG[i / 2] * y; } } (k * h, (k - g).abs() * h.abs()) };
    let mut st: Vec<(f64, f64, u32)> = (0..8).map(|i| (a + (b - a) * i as f64 / 8.0, a + (b - a) * (i + 1) as f64 / 8.0, 0)).collect(); let (mut s, mut lost, mut steps) = (0.0, 0.0, 0);
    while let Some((p, q, d)) = st.pop() { let (k, e) = rule(p, q); steps += 1; if steps > 30_000 { return None; } if k.is_finite() && e < 1e-13 * (1.0 + k.abs()) { s += k; } else if d >= 46 { if !k.is_finite() { return None; } lost += k.abs(); s += k; } else { let m = (p + q) / 2.0; st.push((p, m, d + 1)); st.push((m, q, d + 1)); } }
    if lost > 1e-5 * (1.0 + s.abs()) || !s.is_finite() { None } else { Some(s) }
}
fn env(deg: bool) -> Env { Env { v: vec![], deg } }
/// A number typed into a box, which may itself be a calculation such as √2 or 3/4.
fn boxed(s: &str, deg: bool) -> Res<f64> { afresh(); let t = match s.trim() { "" => return Err("Fill in every box".into()), "∞" | "+∞" => return Ok(1e9), "-∞" | "−∞" => return Ok(-1e9), t => t }; let c = Calc::read(t)?; if !c.letters().is_empty() { return Err("Only numbers here".into()); } let v = c.at(&env(deg)); in_time()?; if v.is_finite() { Ok(v) } else { Err("One of those has no value".into()) } }
fn or_err(r: Res<J>) -> J { r.unwrap_or_else(|e| obj! { "err" => e }) }

// ---------------------------------------------------------------- calculate
/// One calculation. `ans` is the last answer, with `ansi` its imaginary part.
pub fn sci(a: &J) -> J {
    let (x, y) = (a.get("ans").n(), a.get("ansi").n()); let last = if y == 0.0 { format!("({})", js(x)) } else { format!("({}+({})i)", js(x), js(y)) }; let s = a.get("s").s().replace("Ans", &last); if s.trim().is_empty() { return obj! { "t" => "" }; }
    afresh(); or_err((|| {
        let c = Calc::read(&s)?; let l = c.letters(); if crate::edition::FM && l == ["i"] { let (x, y) = cv(&c, a.get("deg").b())?; return Ok(complex(x, y)); } if !l.is_empty() { return Err(if l == ["x"] || l == ["y"] { "Only numbers here. Use Equations or Table for letters".into() } else { format!("{} has no value", l[0]) }); }
        let v = c.at(&env(a.get("deg").b())); in_time()?; if !v.is_finite() { return Err(if c.rough() { "Maths error: that does not settle on a value".into() } else { "Maths error: undefined".to_string() }); } Ok(value(v, if c.rough() { ROUGH } else { FINE }))
    })())
}
/// Work out something with i in it.
fn cv(c: &Calc, deg: bool) -> Res<(f64, f64)> {
    type Z = (f64, f64); let no = || Err("That is not something this can do with complex numbers".to_string()); if !c.bigs.is_empty() { return no(); }
    fn m(a: Z, b: Z) -> Z { (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0) } fn d(a: Z, b: Z) -> Z { let q = b.0 * b.0 + b.1 * b.1; ((a.0 * b.0 + a.1 * b.1) / q, (a.1 * b.0 - a.0 * b.1) / q) }
    fn go(a: &Ast, deg: bool) -> Option<Z> {
        Some(match a {
            Ast::V(v) if v == "i" => (0.0, 1.0), Ast::Neg(a) => { let z = go(a, deg)?; (-z.0, -z.1) } Ast::Add(a, b) => { let (p, q) = (go(a, deg)?, go(b, deg)?); (p.0 + q.0, p.1 + q.1) } Ast::Sub(a, b) => { let (p, q) = (go(a, deg)?, go(b, deg)?); (p.0 - q.0, p.1 - q.1) } Ast::Mul(a, b) => m(go(a, deg)?, go(b, deg)?), Ast::Div(a, b) => d(go(a, deg)?, go(b, deg)?),
            Ast::Fun(F::Abs, a) => { let z = go(a, deg)?; (z.0.hypot(z.1), 0.0) } Ast::Fun(F::Exp, a) => { let z = go(a, deg)?; (z.0.exp() * z.1.cos(), z.0.exp() * z.1.sin()) }
            Ast::Pow(b, p) => { let (b, p) = (go(b, deg)?, go(p, deg)?); if p.1 == 0.0 && is_int(p.0) && p.0.abs() <= 200.0 { let mut r = (1.0, 0.0); for _ in 0..p.0.abs() as i32 { r = m(r, b); } if p.0 < 0.0 { d((1.0, 0.0), r) } else { r } } else if b == (0.0, 0.0) { (0.0, 0.0) } else { let l = (b.0.hypot(b.1).ln(), b.1.atan2(b.0)); let e = m(l, p); (e.0.exp() * e.1.cos(), e.0.exp() * e.1.sin()) } }
            Ast::Fun(F::Sqrt, a) => { let z = go(a, deg)?; let r = z.0.hypot(z.1); (((r + z.0) / 2.0).max(0.0).sqrt(), ((r - z.0) / 2.0).max(0.0).sqrt() * if z.1 < 0.0 { -1.0 } else { 1.0 }) }
            a => { let v = ev(a, &env(deg)); if v.is_nan() { return None; } (v, 0.0) }
        })
    }
    match go(&c.ast, deg) { Some(z) if z.0.is_finite() && z.1.is_finite() => { let s = 1e-13 * z.0.hypot(z.1).max(1e-3); Ok((if z.0.abs() < s { 0.0 } else { z.0 }, if z.1.abs() < s { 0.0 } else { z.1 })) } Some(_) => Err("Maths error: undefined".into()), None => no() }
}
fn times_i(v: f64, t: String) -> String { if v == 1.0 { "i".into() } else if v == -1.0 { "-i".into() } else { t + "\\,i" } }
/// x + yi, exactly when both parts are neat, and the modulus and argument.
fn complex(x: f64, y: f64) -> J {
    if y == 0.0 { return value(x, ROUGH); } let ex = |v: f64| exact(v, ROUGH).or_else(|| if (v - rnd(v)).abs() < 1e-11 * v.abs().max(1.0) { Some(js(rnd(v))) } else { None }); let join = |a: String, b: String| if x == 0.0 { b } else if b.starts_with('-') { a + &b } else { format!("{a}+{b}") }; let near = |v: f64| js(prec_num(v, 10.0));
    let (dx, dy) = (near(x), near(y)); let dec = join(dx, times_i(y, dy)); let h = match (ex(x), ex(y)) { (Some(a), Some(b)) => join(a, times_i(prec_num(y, 11.0), b)), _ => String::new() }; let arg = y.atan2(x); let polar = format!("{}\\left(\\cos\\theta+i\\sin\\theta\\right),\\quad \\theta={}", ex(x.hypot(y)).unwrap_or_else(|| near(x.hypot(y))), ex(arg).unwrap_or_else(|| near(arg)));
    let same = h == dec; obj! { "h" => if same || h.is_empty() { String::new() } else { mathml(&h) }, "q" => if same { "=" } else { "≈" }, "t" => mathml(&dec), "v" => x, "vi" => y, "polar" => mathml(&polar) }
}

// ---------------------------------------------------------------- tables
pub fn table(a: &J) -> J {
    afresh(); or_err((|| {
        let deg = a.get("deg").b(); let fs: Vec<Calc> = a.get("f").arr().iter().map(|x| x.s()).filter(|s| !s.trim().is_empty()).map(|s| one_side(s)).collect::<Res<_>>()?; if fs.is_empty() { return Ok(obj! { "rows" => Vec::<J>::new() }); } let mut l: Vec<String> = fs.iter().flat_map(|f| f.letters()).collect(); l.sort(); l.dedup(); if l.len() > 1 { return Err("Use one letter in a table".into()); } let x = l.first().cloned().unwrap_or("x".into());
        let (p, q, s) = (boxed(a.get("from").s(), deg)?, boxed(a.get("to").s(), deg)?, boxed(a.get("step").s(), deg)?); if s <= 0.0 || q < p { return Err("The table has to go up: start below end, and a step above 0".into()); } let n = ((q - p) / s + 1e-9).floor(); if n > 200.0 { return Err("That is more than 200 rows. Use a bigger step".into()); }
        let cell = |v: f64| if v.is_finite() { neat(prec_num(v, 8.0), 10.0) } else { "error".into() }; let rows = (0..=n as usize).map(|i| { let t = round(p + s * i as f64, 12.0); let mut e = env(deg); e.set(&x, t); let mut r = vec![J::from(cell(t))]; r.extend(fs.iter().map(|f| J::from(cell(f.at(&e))))); J::Arr(r) }).collect::<Vec<_>>(); in_time()?; Ok(obj! { "x" => x.as_str(), "rows" => rows })
    })())
}
/// f(x) or y = f(x): the part that gives the value.
fn one_side(s: &str) -> Res<Calc> { let t = s.split_once('=').map_or(s, |p| p.1); Calc::read(t) }

// ---------------------------------------------------------------- equations
/// Every root of a polynomial as (real, imaginary), found all together. The number on its own comes first.
fn all_roots(p: &[f64]) -> Vec<(f64, f64)> {
    let n = p.len() - 1; let l = p[n]; let c: Vec<f64> = p.iter().map(|x| x / l).collect(); let big = 1.0 + c[..n].iter().map(|x| x.abs()).fold(0.0, f64::max).min(1e6); let m = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0); let dv = |a: (f64, f64), b: (f64, f64)| { let d = b.0 * b.0 + b.1 * b.1; ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d) };
    let at = |z: (f64, f64)| c.iter().rev().fold((0.0, 0.0), |r, k| { let t = m(r, z); (t.0 + k, t.1) }); let size = big.min(c[0].abs().powf(1.0 / n as f64).max(0.5) * 1.5); let mut z: Vec<(f64, f64)> = (0..n).map(|k| { let a = 0.4 + 6.283185307 * k as f64 / n as f64; (size * a.cos(), size * a.sin()) }).collect();
    for _ in 0..900 { let mut d = 0.0f64; for i in 0..n { let mut q = (1.0, 0.0); for j in 0..n { if i != j { q = m(q, (z[i].0 - z[j].0, z[i].1 - z[j].1)); } } if q == (0.0, 0.0) { z[i].0 += 1e-6; d = 1.0; continue; } let s = dv(at(z[i]), q); z[i] = (z[i].0 - s.0, z[i].1 - s.1); d = d.max((s.0.abs() + s.1.abs()) / (1.0 + z[i].0.abs() + z[i].1.abs())); } if d < 1e-16 { break; } } z
}
/// Roots gathered so that repeated ones count once: (real, imaginary, how many times).
pub fn poly_roots(p: &[f64]) -> Vec<(f64, f64, usize)> {
    let z = all_roots(p); let scale = |x: f64, y: f64| 1.0 + x.abs() + y.abs(); let mut left = z; let mut o: Vec<(f64, f64, usize)> = vec![]; let top = p.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    while let Some(a) = left.pop() {
        let mut g = vec![a]; left.retain(|b| { let same = (a.0 - b.0).abs() + (a.1 - b.1).abs() < 4e-3 * scale(a.0, a.1); if same { g.push(*b); } !same }); let k = g.len() as f64; let (x, y) = (g.iter().map(|z| z.0).sum::<f64>() / k, g.iter().map(|z| z.1).sum::<f64>() / k);
        // a close group is one repeated root only if the polynomial and its gradients vanish there too
        let flat = |x: f64| { let mut q = p.to_vec(); for _ in 0..g.len() { if q.iter().rev().fold(0.0, |r, c| r * x + c).abs() > 1e-7 * top * scale(x, 0.0).powi(q.len() as i32) { return false; } q = q.iter().enumerate().skip(1).map(|(i, c)| i as f64 * c).collect(); } true };
        if g.len() > 1 && y.abs() < 1e-6 && flat(x) { o.push((x, 0.0, g.len())); } else if g.len() > 1 && y.abs() > 1e-3 && g.iter().all(|z| (z.0 - x).abs() + (z.1 - y).abs() < 1e-6) { o.push((x, y, g.len())); } else { for z in g { o.push((z.0, if z.1.abs() < 1e-8 * scale(z.0, 0.0) { 0.0 } else { z.1 }, 1)); } }
    }
    for r in o.iter_mut() { if r.1 == 0.0 { if r.2 > 1 { let mut q = p.to_vec(); for _ in 1..r.2 { q = q.iter().enumerate().skip(1).map(|(i, c)| i as f64 * c).collect(); } for _ in 0..8 { let (f, d) = q.iter().rev().fold((0.0, 0.0), |(f, d), c| (f * r.0 + c, d * r.0 + f)); if d == 0.0 || (f / d).abs() > 1e-2 * scale(r.0, 0.0) { break; } r.0 -= f / d; } } let (f, d) = p.iter().rev().fold((0.0, 0.0), |(f, d), c| (f * r.0 + c, d * r.0 + f)); if r.2 == 1 && d != 0.0 { let s = f / d; if s.abs() < 1e-6 * scale(r.0, 0.0) { r.0 -= s; } } for q in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0] { let t = rnd(r.0 * q) / q; if (t - r.0).abs() < 1e-7 * scale(r.0, 0.0) && p.iter().rev().fold(0.0, |a, c| a * t + c).abs() < 1e-12 * top * scale(t, 0.0).powi(p.len() as i32) { r.0 = t; break; } } } } o.sort_by(|a, b| a.0.total_cmp(&b.0)); o
}
fn named(x: &str, v: f64, tex: Option<String>) -> J { let mut r = value(v, ROUGH); let h = tex.or_else(|| exact(v, ROUGH)); r.set("n", mathml(&format!("{x}="))); r.set("h", h.filter(|_| !is_int(prec_num(v, 11.0))).map(|t| mathml(&t)).unwrap_or_default()); r }
/// A polynomial from its coefficients, highest power first.
pub fn polynomial(a: &J) -> J {
    or_err((|| {
        let l = a.get("c").arr(); if l.iter().all(|x| x.s().trim().is_empty()) { return Ok(obj! { "rows" => Vec::<J>::new() }); } let mut p: Vec<f64> = l.iter().rev().map(|x| if x.s().trim().is_empty() { Ok(0.0) } else { boxed(x.s(), false) }).collect::<Res<_>>()?; while p.last() == Some(&0.0) { p.pop(); } if p.len() < 2 { return Err("Put a number other than 0 beside a power of x".into()); }
        let z = poly_roots(&p); let whole = p.iter().all(|c| is_int(*c) && c.abs() < 1e6); let times = |m: usize| match m { 1 => String::new(), 2 => "repeated root".into(), m => format!("repeated {m} times") }; let disc = if p.len() == 3 { p[1] * p[1] - 4.0 * p[0] * p[2] } else { 0.0 };
        let rows: Vec<J> = z.iter().filter(|r| r.1 == 0.0).map(|r| { let up = if p.len() == 3 && whole && disc > 0.0 { Some(surds(-p[1], if (r.0 - (-p[1] / (2.0 * p[2]))) * p[2] > 0.0 { 1.0 } else { -1.0 }, disc, 2.0 * p[2])) } else { None }; let mut j = named("x", r.0, up); j.set("note", times(r.2)); j }).collect();
        let ex = |v: f64| if is_int(prec_num(v, 11.0)) { js(prec_num(v, 11.0)) } else { exact(v, ROUGH).unwrap_or_else(|| js(prec_num(v, 8.0))) };
        let cx: Vec<J> = z.iter().filter(|r| r.1 > 0.0).map(|r| { let (re, im) = if p.len() == 3 && whole { (fr(-p[1], 2.0 * p[2]), surds(0.0, 1.0, -disc, (2.0 * p[2]).abs())) } else { (ex(r.0), ex(r.1)) }; let im = if im == "1" { "i".into() } else { im + "\\,i" }; J::from(mathml(&format!("x={}\\pm {im}", if re == "0" || r.0.abs() < 1e-12 { String::new() } else { re }))) }).collect();
        // where it turns, as a calculator would say it
        let mut turn = vec![]; if p.len() == 3 || p.len() == 4 { let d: Vec<f64> = p.iter().enumerate().skip(1).map(|(i, c)| i as f64 * c).collect(); for r in poly_roots(&d).iter().filter(|r| r.1 == 0.0 && r.2 == 1) { let y = p.iter().rev().fold(0.0, |a, c| a * r.0 + c); let bend = d.iter().enumerate().skip(1).map(|(i, c)| i as f64 * c * r.0.powi(i as i32 - 1)).sum::<f64>(); turn.push(obj! { "n" => if bend > 0.0 { "Minimum" } else { "Maximum" }, "h" => mathml(&format!("\\left({},\\;{}\\right)", ex(r.0), ex(y))) }); } }
        Ok(obj! { "note" => if rows.is_empty() { "No real roots." } else { "" }, "rows" => rows, "cx" => cx, "turn" => turn })
    })())
}
/// Simultaneous linear equations, from the numbers in front of x, y (and z) and the number on the right.
pub fn linear(a: &J) -> J {
    or_err((|| {
        let g = a.get("m").arr(); let n = g.len(); if g.iter().all(|r| r.arr().iter().all(|x| x.s().trim().is_empty())) { return Ok(obj! { "rows" => Vec::<J>::new() }); } let mut m: Vec<Vec<f64>> = g.iter().map(|r| r.arr().iter().map(|x| if x.s().trim().is_empty() { Ok(0.0) } else { boxed(x.s(), false) }).collect::<Res<Vec<f64>>>()).collect::<Res<_>>()?; if n < 2 || m.iter().any(|r| r.len() != n + 1) { return Err("Fill in every box".into()); }
        let mut r = 0; for c in 0..n { let p = (r..n).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs())); let Some(p) = p.filter(|p| m[*p][c].abs() > 1e-10) else { continue }; m.swap(r, p); for i in 0..n { if i != r { let f = m[i][c] / m[r][c]; for j in 0..=n { m[i][j] -= f * m[r][j]; } } } r += 1; }
        if r < n { let none = m[r..].iter().any(|l| l[n].abs() > 1e-9); return Ok(obj! { "rows" => Vec::<J>::new(), "note" => if none { "No solutions: these equations contradict each other." } else { "Endless solutions: at least one equation repeats the others." } }); }
        Ok(obj! { "rows" => (0..n).map(|i| named(["x", "y", "z"][i], m[i][n] / m[i][i], None)).collect::<Vec<_>>() })
    })())
}
/// Values of the one letter that make an equation true, searched for between two numbers, or everywhere.
pub fn solve(a: &J) -> J {
    afresh(); or_err((|| {
        let s = a.get("s").s(); if s.trim().is_empty() { return Ok(obj! { "rows" => Vec::<J>::new() }); } if s.contains(['<', '>', '≤', '≥']) { return Err("This solves equations. For an inequality, solve it with = and then sketch it".into()); } let deg = a.get("deg").b(); let p: Vec<&str> = s.split('=').collect(); if p.len() > 2 { return Err("Use one equals sign".into()); } if p.iter().any(|t| t.trim().is_empty()) { return Err("Something is missing beside the equals sign".into()); }
        let f = p.iter().map(|t| Calc::read(t)).collect::<Res<Vec<_>>>()?; let mut l: Vec<String> = f.iter().flat_map(|c| c.letters()).collect(); l.sort(); l.dedup(); if l.len() > 1 { return Err(format!("This finds one number, so use one letter. There are {} here", l.len())); }
        let Some(x) = l.first().cloned() else { let y = f.iter().map(|c| c.at(&env(deg))).collect::<Vec<_>>(); return Ok(obj! { "rows" => Vec::<J>::new(), "note" => if y.len() == 2 && (y[0] - y[1]).abs() < 1e-9 * (1.0 + y[0].abs()) { "True, but there is no letter to find." } else { "There is no letter to find." } }) };
        // answers repeat every turn only when the letter is always inside sin, cos, tan or their kin
        fn turns(a: &Ast, x: &str) -> bool { match a { Ast::V(v) => v != x, Ast::N(..) | Ast::Fun(F::Sin | F::Cos | F::Tan | F::Sec | F::Cosec | F::Cot, _) => true, Ast::Neg(a) | Ast::Fact(a) | Ast::Fun(_, a) => turns(a, x), Ast::Add(a, b) | Ast::Sub(a, b) | Ast::Mul(a, b) | Ast::Div(a, b) | Ast::Pow(a, b) | Ast::LogB(a, b) | Ast::Choose(_, a, b) => turns(a, x) && turns(b, x) } }
        let wave = f.iter().all(|c| c.bigs.is_empty() && turns(&c.ast, &x)); let lim = |k: &str, d: f64| -> Res<f64> { let t = a.get(k).s(); if t.trim().is_empty() { Ok(d) } else { boxed(t, deg) } }; let set = !a.get("lo").s().trim().is_empty() || !a.get("hi").s().trim().is_empty(); let span = if set || wave { let (p, q) = (lim("lo", if wave { 0.0 } else { -100.0 })?, lim("hi", if !wave { 100.0 } else if deg { 360.0 } else { 2.0 * PI })?); Some(if p < q { (p, q) } else { (q, p) }) } else { None };
        let mut e = env(deg); e.set(&x, 0.0); let cell = std::cell::RefCell::new(e); let side = |i: usize, t: f64| { let mut e = cell.borrow_mut(); e.set(&x, t); f[i].at(&e) }; let at = |t: f64| if f.len() == 2 { side(0, t) - side(1, t) } else { side(0, t) }; let mag = |t: f64| if f.len() == 2 { side(0, t).abs() + side(1, t).abs() } else { side(0, t).abs() };
        let big = if f.iter().any(|c| !c.bigs.is_empty()) { 400 } else { 9000 }; let grid = |i: usize| match span { Some((a, b)) => a + (b - a) * i as f64 / big as f64, None => ((i as f64 / big as f64 - 0.5) * 18.0).sinh() }; let ys: Vec<f64> = (0..=big).map(|i| at(grid(i))).collect(); in_time()?; if !ys.iter().any(|y| y.is_finite()) { return Ok(obj! { "rows" => Vec::<J>::new(), "note" => "That has no value anywhere in the range.", "x" => x, "range" => span.is_some() }); }
        if (0..=big).filter(|i| ys[*i].is_finite() && ys[*i].abs() <= 1e-13 * (1.0 + mag(grid(*i)))).count() > big / 40 { return Ok(obj! { "rows" => Vec::<J>::new(), "note" => format!("True for every value of {x}, or for a whole stretch of them."), "x" => x }); }
        let cut = |g: &dyn Fn(f64) -> f64, mut a: f64, mut b: f64| { let mut fa = g(a); for _ in 0..140 { let m = (a + b) / 2.0; let y = g(m); if fa * y <= 0.0 { b = m; } else { a = m; fa = y; } } (a + b) / 2.0 }; let slope = |t: f64| { let h = 1e-5 * t.abs().max(1.0); (at(t + h) - at(t - h)) / (2.0 * h) }; let mut o: Vec<f64> = vec![];
        for i in 0..=big { let y = ys[i]; if y == 0.0 { o.push(grid(i)); continue; } if (i == 0 || i == big) && span.is_some() && y.abs() < 1e-14 * (1.0 + mag(grid(i))) { o.push(grid(i)); continue; } if i == 0 { continue; } let (a, b, ya) = (grid(i - 1), grid(i), ys[i - 1]); if ya == 0.0 { continue; }
            if ya.is_finite() && y.is_finite() { if ya * y < 0.0 { let r = cut(&at, a, b); if at(r).abs() < 1e-3 * (1.0 + ya.abs().min(y.abs())) { o.push(r); } } else if i < big && y.abs() <= ya.abs() && ys[i + 1].is_finite() && y.abs() <= ys[i + 1].abs() { let c = grid(i + 1); if slope(a) * slope(c) < 0.0 { let r = cut(&slope, a, c); if at(r).abs() <= 1e-9 * ya.abs().max(ys[i + 1].abs()) { o.push(r); } } } }
            else if ya.is_finite() != y.is_finite() { let (mut g, mut h) = if y.is_finite() { (b, a) } else { (a, b) }; for _ in 0..200 { let m = (g + h) / 2.0; if at(m).is_finite() { g = m; } else { h = m; } } if at(g).abs() < 1e-6 { o.push(g); } } }
        in_time()?; // a whole number or simple fraction that fits exactly is the answer, not the decimal beside it
        for t in o.iter_mut() { for q in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 9.0, 10.0] { let w = rnd(*t * q) / q; if (w - *t).abs() < 2e-7 * t.abs().max(1.0) && at(w).abs() <= 1e-13 * (1.0 + mag(w)) { *t = w; break; } } } o.sort_by(f64::total_cmp); o.dedup_by(|a, b| (*a - *b).abs() < 1e-6 * (1.0 + b.abs()));
        // with this many, the useful ones are those in the first turn
        if span.is_none() && o.len() > 20 { let mut b = a.clone(); b.set("lo", "0"); b.set("hi", if deg { "360" } else { "2π" }); let mut r = solve(&b); if r.get("err").is_null() { r.set("note", format!("There are a great many solutions. {} from 0 to {}.", if r.get("rows").arr().is_empty() { "None are" } else { "These are" }, if deg { "360" } else { "2π" })); } return Ok(r); }
        let many = o.len() > 60; let unit = if deg && wave { "°" } else { "" }; let rows: Vec<J> = o.iter().take(60).map(|t| { let mut r = named(&x, *t, None); if !unit.is_empty() { let d = r.get("t").s().to_string() + unit; r.set("t", d); r.set("h", ""); r.set("q", "="); } r }).collect();
        Ok(obj! { "note" => if rows.is_empty() { if wave && !set { if deg { "No solutions from 0° to 360°. Fill in From and To to look elsewhere." } else { "No solutions from 0 to 2π. Fill in From and To to look elsewhere." } } else if span.is_some() { "No solutions in this range." } else { "No solutions found." } } else if many { "Only the first 60 are shown." } else { "" }, "rows" => rows, "x" => x, "range" => span.is_some() })
    })())
}

// ---------------------------------------------------------------- matrices
pub type M = Vec<Vec<f64>>;
pub fn det(a: &M) -> f64 { let n = a.len(); if n == 1 { return a[0][0]; } (0..n).map(|j| { let m: M = a[1..].iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, x)| *x).collect()).collect(); a[0][j] * det(&m) * if j % 2 == 1 { -1.0 } else { 1.0 } }).sum() }
fn mtex(a: &M) -> String { format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", a.iter().map(|r| r.iter().map(|v| { let v = if v.abs() < 1e-12 { 0.0 } else { *v }; if is_int(prec_num(v, 11.0)) { js(prec_num(v, 11.0)) } else { exact(v, ROUGH).unwrap_or_else(|| js(prec_num(v, 6.0))) } }).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join("\\\\")) }
/// What can be done with matrices A and B: op is add, sub, mul, square, det, inv or t. `swap` works on B instead, or the other way round.
pub fn matrix(a: &J) -> J {
    or_err((|| {
        let get = |k: &str| -> Res<M> { a.get(k).arr().iter().map(|r| r.arr().iter().map(|x| if x.s().trim().is_empty() { Ok(0.0) } else { boxed(x.s(), false) }).collect()).collect() }; let (p, q) = if a.get("swap").b() { (get("b")?, get("a")?) } else { (get("a")?, get("b")?) }; let size = |m: &M| (m.len(), m.first().map_or(0, |r| r.len())); let ((r, c), (s, t)) = (size(&p), size(&q)); if r == 0 || c == 0 { return Err("Fill in the matrix".into()); }
        let mul = |a: &M, b: &M| -> M { a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().enumerate().map(|(k, x)| x * b[k][j]).sum()).collect()).collect() }; let sq = || if r == c { Ok(()) } else { Err("Only a square matrix has that".to_string()) };
        let h = match a.get("op").s() {
            k @ ("add" | "sub") => { if (r, c) != (s, t) { return Err("They must be the same size".into()); } let g = if k == "add" { 1.0 } else { -1.0 }; mtex(&p.iter().zip(&q).map(|(a, b)| a.iter().zip(b).map(|(x, y)| x + g * y).collect()).collect()) }
            "mul" => { if c != s { return Err(format!("The first has {c} columns and the second has {s} rows, so they cannot be multiplied this way round")); } mtex(&mul(&p, &q)) } "square" => { sq()?; mtex(&mul(&p, &p)) } "t" => mtex(&(0..c).map(|j| p.iter().map(|r| r[j]).collect()).collect()),
            "det" => { sq()?; let v = value(det(&p), ROUGH); let h = v.get("h").s().to_string(); return Ok(obj! { "h" => if h.is_empty() { v.get("t").s().to_string() } else { h } }); }
            "inv" => { sq()?; let d = det(&p); if d.abs() < 1e-11 { return Err("The determinant is 0, so there is no inverse".into()); } if r == 1 { mtex(&vec![vec![1.0 / d]]) } else { mtex(&(0..r).map(|i| (0..r).map(|j| { let m: M = p.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, r)| r.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, x)| *x).collect()).collect(); det(&m) * if (i + j) % 2 == 1 { -1.0 } else { 1.0 } / d }).collect()).collect()) } } _ => return Err("Choose what to do".into())
        }; Ok(obj! { "h" => mathml(&h) })
    })())
}

// ---------------------------------------------------------------- distributions
fn poisson(l: f64, k: f64) -> f64 { if k < 0.0 { 0.0 } else { let mut p = (-l).exp(); let mut i = 1.0; while i <= k { p *= l / i; i += 1.0; } p } }
fn chi(v: f64, x: f64) -> f64 { let (a, x) = (v / 2.0, x / 2.0); if x <= 0.0 { return 0.0; } let (mut t, mut s, mut n) = (1.0 / a, 1.0 / a, a); for _ in 0..4000 { n += 1.0; t *= x / n; s += t; if t < s * 1e-16 { break; } } let half = |mut z: f64| { let mut g = 0.0; while z > 1.0 { z -= 1.0; g += f64::ln(z); } g + if z == 0.5 { PI.sqrt().ln() } else { 0.0 } }; (s.ln() + a * x.ln() - x - half(a)).exp().min(1.0) }
pub fn dist(a: &J) -> J {
    or_err((|| {
        let v: Vec<f64> = a.get("v").arr().iter().map(|x| boxed(x.s(), false)).collect::<Res<_>>()?; let g = |i: usize| v.get(i).copied().unwrap_or(f64::NAN); let f6 = |x: f64| if x.is_finite() { js(prec_num(x, 6.0)).replace('-', "−") } else { "–".into() }; let row = |t: &str, x: f64| obj! { "h" => mathml(t), "v" => f6(x) };
        let (m, s, whole) = (g(0), g(1), |x: f64| is_int(x) && x >= 0.0); let three = |eq: f64, le: f64, ge: f64| vec![row("P(X=x)", eq), row("P(X\\le x)", le), row("P(X\\ge x)", ge)]; let sure = |ok: bool, t: &str| if ok { Ok(()) } else { Err(t.to_string()) };
        let rows = match a.get("k").s() {
            "bin" => { let x = g(2); sure(is_int(m) && m > 0.0 && m <= 1000.0 && (0.0..=1.0).contains(&s) && is_int(x), "Needs whole numbers n and x, and p between 0 and 1")?; three(binPdf(m, s, x), binCdf(m, s, x), 1.0 - binCdf(m, s, x - 1.0)) }
            "nor" => { sure(s > 0.0, "Needs σ above 0")?; vec![row("P(a<X<b)", normCdf(g(3), m, s) - normCdf(g(2), m, s)), row("P(X<b)", normCdf(g(3), m, s)), row("P(X>a)", 1.0 - normCdf(g(2), m, s))] }
            "inv" => { sure(s > 0.0 && g(2) > 0.0 && g(2) < 1.0, "Needs σ above 0 and an area between 0 and 1")?; vec![row("x", m + s * invPhi(g(2))), row("z", invPhi(g(2)))] }
            "poi" => { sure(m > 0.0 && m <= 500.0 && whole(s) && s <= 5000.0, "Needs λ above 0 and a whole number x")?; let le = |x: f64| (0..=x as usize).map(|k| poisson(m, k as f64)).sum::<f64>().min(1.0); three(poisson(m, s), le(s), if s == 0.0 { 1.0 } else { 1.0 - le(s - 1.0) }) }
            "geo" => { sure(m > 0.0 && m <= 1.0 && is_int(s) && s >= 1.0, "Needs p between 0 and 1, and x a whole number from 1")?; three(m * (1.0 - m).powf(s - 1.0), 1.0 - (1.0 - m).powf(s), (1.0 - m).powf(s - 1.0)) }
            "neg" => { let x = g(2); sure(is_int(m) && m >= 1.0 && s > 0.0 && s <= 1.0 && is_int(x) && x >= m && x <= 1000.0, "Needs whole numbers r and x with x at least r, and p between 0 and 1")?; let p = |k: f64| nCr(k - 1.0, m - 1.0) * s.powf(m) * (1.0 - s).powf(k - m); let le = (m as usize..=x as usize).map(|k| p(k as f64)).sum::<f64>().min(1.0); three(p(x), le, 1.0 - le + p(x)) }
            _ => { sure(is_int(m) && (1.0..=200.0).contains(&m) && s > 0.0 && s < 1.0, "Needs whole degrees of freedom, and a significance level between 0 and 1")?; vec![row("\\text{critical value}", bisect(|x| chi(m, x) - (1.0 - s), 0.0, 1000.0))] }
        }; Ok(obj! { "rows" => rows })
    })())
}
