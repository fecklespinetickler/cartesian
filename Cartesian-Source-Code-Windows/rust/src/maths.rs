//! Numbers and text: random numbers, formatting helpers for writing questions, and numerical methods.
#[cfg(not(target_arch = "wasm32"))] use std::collections::hash_map::RandomState;
use std::f64::consts::PI;
#[cfg(not(target_arch = "wasm32"))] use std::hash::{BuildHasher, Hasher};

// ---------------------------------------------------------------- random
/// Small seeded generator. The same seed always gives the same question.
#[derive(Clone)]
pub struct Rng { a: u32 }

impl Rng {
    pub fn new(seed: u32) -> Rng { let mut r = Rng { a: seed }; for _ in 0..4 { r.next(); } r }
    pub fn next(&mut self) -> f64 {
        self.a = self.a.wrapping_add(0x6D2B79F5);
        let a = self.a;
        let mut t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        (t ^ (t >> 14)) as f64 / 4294967296.0
    }
    pub fn below(&mut self, n: usize) -> usize { (self.next() * n as f64) as usize }
    pub fn int(&mut self, lo: f64, hi: f64) -> f64 { lo + (self.next() * (hi - lo + 1.0)).floor() }
    pub fn nz(&mut self, lo: f64, hi: f64) -> f64 { loop { let v = self.int(lo, hi); if v != 0.0 { return v; } } }
    pub fn bool(&mut self) -> bool { self.next() < 0.5 }
    pub fn pick<T: Clone>(&mut self, a: &[T]) -> T { a[self.below(a.len())].clone() }
    pub fn shuffle<T>(&mut self, mut v: Vec<T>) -> Vec<T> { for i in (1..v.len()).rev() { let j = self.below(i + 1); v.swap(i, j); } v }
    pub fn until<T>(&mut self, mut make: impl FnMut(&mut Rng) -> T, ok: impl Fn(&T) -> bool) -> T {
        for _ in 0..5000 { let v = make(self); if ok(&v) { return v; } }
        panic!("no valid parameters")
    }
}
/// A fresh seed from the operating system's randomness.
/// In the web version the clock and random numbers come from the page.
#[cfg(target_arch = "wasm32")]
mod page { #[link(wasm_import_module = "page")] extern "C" { pub fn now() -> f64; pub fn today() -> f64; pub fn random() -> f64; } }
#[cfg(target_arch = "wasm32")]
pub fn new_seed() -> u32 { unsafe { page::random() as u32 } }
#[cfg(target_arch = "wasm32")]
pub fn now_ms() -> f64 { unsafe { page::now() } }
/// Days since 1970 where the user is.
#[cfg(target_arch = "wasm32")]
pub fn page_day() -> i64 { unsafe { page::today() as i64 } }
#[cfg(not(target_arch = "wasm32"))]
pub fn new_seed() -> u32 { let mut h = RandomState::new().build_hasher(); h.write_u64(now_ms() as u64); h.finish() as u32 }
#[cfg(not(target_arch = "wasm32"))]
pub fn now_ms() -> f64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(0.0) }

// ---------------------------------------------------------------- text
/// Anything that can fill a gap in a `t!` template.
pub trait Put { fn put(&self, s: &mut String); }
impl Put for f64 { fn put(&self, s: &mut String) { s.push_str(&js(*self)) } }
impl Put for str { fn put(&self, s: &mut String) { s.push_str(self) } }
impl Put for String { fn put(&self, s: &mut String) { s.push_str(self) } }
impl Put for char { fn put(&self, s: &mut String) { s.push(*self) } }
impl Put for usize { fn put(&self, s: &mut String) { s.push_str(&self.to_string()) } }
impl Put for i64 { fn put(&self, s: &mut String) { s.push_str(&self.to_string()) } }
impl Put for u32 { fn put(&self, s: &mut String) { s.push_str(&self.to_string()) } }
impl<T: Put + ?Sized> Put for &T { fn put(&self, s: &mut String) { (**self).put(s) } }

/// Shortest text for a number; whole numbers have no decimal point.
pub fn js(x: f64) -> String {
    if x == 0.0 { return "0".into(); }
    if x.is_nan() { return "NaN".into(); }
    if x.is_infinite() { return if x > 0.0 { "Infinity" } else { "-Infinity" }.into(); }
    let a = x.abs();
    if a >= 1e21 || a < 1e-6 { let s = format!("{x:e}"); return if let Some((m, e)) = s.split_once('e') { if e.starts_with('-') { format!("{m}e{e}") } else { format!("{m}e+{e}") } } else { s }; }
    format!("{x}")
}
/// Round a positive decimal string half up after `keep` characters of digits.
fn half_up(digits: &str, keep: usize) -> String {
    let b: Vec<u8> = digits.bytes().collect();
    let mut out: Vec<u8> = b[..keep].to_vec();
    if b.get(keep).map_or(false, |d| *d >= b'5') {
        let mut i = keep;
        loop { if i == 0 { out.insert(0, b'1'); break; } i -= 1; if out[i] == b'9' { out[i] = b'0'; } else { out[i] += 1; break; } }
    }
    String::from_utf8(out).unwrap()
}
/// Fixed decimal places, rounding exact halves up.
pub fn fixed(x: f64, n: f64) -> String {
    let n = n as usize; if !x.is_finite() { return js(x); }
    let long = format!("{:.60}", x.abs()); let (i, f) = long.split_once('.').unwrap();
    let r = half_up(&format!("{i}{f}"), i.len() + n); let w = r.len() - n;
    let body = if n == 0 { r } else { format!("{}.{}", &r[..w], &r[w..]) };
    if x < 0.0 { format!("-{body}") } else { body }
}
/// The number nearest to x with n significant figures.
pub fn prec_num(x: f64, n: f64) -> f64 {
    if x == 0.0 || !x.is_finite() { return x; }
    let s = format!("{:.60e}", x.abs()); let (m, e) = s.split_once('e').unwrap(); let d: String = m.chars().filter(|c| *c != '.').collect();
    let r = half_up(&d, n as usize); let e: i32 = e.parse::<i32>().unwrap() - (r.len() as i32 - 1) + (r.len() as i32 - n as i32);
    format!("{r}e{e}").parse::<f64>().unwrap() * x.signum()
}
pub fn rnd(x: f64) -> f64 { (x + 0.5).floor() }
pub fn sgn(x: f64) -> f64 { if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 } }
pub fn round(x: f64, d: f64) -> f64 { let k = 10f64.powf(d); rnd((x + f64::EPSILON * sgn(x)) * k) / k }
/// Significant figures, never in exponent form.
pub fn sf(x: f64, n: f64) -> String { if x == 0.0 { return "0".into(); } let p = prec_num(x, n); let d = (n - 1.0 - (p.abs().log10() + 1e-12).floor()).max(0.0); fixed(p, d.min(12.0)) }
pub fn dp(x: f64, n: f64) -> String { let r = round(x, n); fixed(if r == 0.0 { 0.0 } else { r }, n) }
/// Plain number text without floating-point noise.
pub fn nm(x: f64) -> String { js(prec_num(x, 12.0)) }
pub fn pad(s: &str, n: usize, c: char) -> String { let mut o = String::new(); for _ in s.chars().count()..n { o.push(c); } o + s }
pub fn or(a: impl AsRef<str>, b: &str) -> String { if a.as_ref().is_empty() { b.into() } else { a.as_ref().into() } }
pub fn is_int(x: f64) -> bool { x.is_finite() && x.fract() == 0.0 }
pub fn len<T>(a: &[T]) -> f64 { a.len() as f64 }
pub fn hyp(a: &[f64]) -> f64 { a.iter().map(|x| x * x).sum::<f64>().sqrt() }
pub fn fmax(a: &[f64]) -> f64 { a.iter().cloned().fold(f64::NEG_INFINITY, f64::max) }
pub fn fmin(a: &[f64]) -> f64 { a.iter().cloned().fold(f64::INFINITY, f64::min) }
pub fn dot(a: &[f64], b: &[f64]) -> f64 { a.iter().zip(b).map(|(x, y)| x * y).sum() }
pub fn plus(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn sorted(a: &[f64]) -> Vec<f64> { let mut v = a.to_vec(); v.sort_by(f64::total_cmp); v }
pub fn sum(a: &[f64]) -> f64 { a.iter().sum() }
pub fn cat<T: Clone>(a: &[T], b: &[T]) -> Vec<T> { let mut v = a.to_vec(); v.extend_from_slice(b); v }

pub fn gcd(a: f64, b: f64) -> f64 { let (mut a, mut b) = (a.abs(), b.abs()); while b != 0.0 { let t = a % b; a = b; b = t; } if a == 0.0 { 1.0 } else { a } }
fn low(a: f64, b: f64) -> (f64, f64) { let (a, b) = if b < 0.0 { (-a, -b) } else { (a, b) }; let g = gcd(a, b); (a / g, b / g) }
/// Fraction in lowest terms, as LaTeX.
pub fn fr(a: f64, b: f64) -> String { let (a, b) = low(a, b); if b == 1.0 { js(a) } else { format!("{}\\frac{{{}}}{{{}}}", if a < 0.0 { "-" } else { "" }, js(a.abs()), js(b)) } }
/// Fraction in lowest terms, as typed.
pub fn frs(a: f64, b: f64) -> String { let (a, b) = low(a, b); if b == 1.0 { js(a) } else { format!("{}/{}", js(a), js(b)) } }
/// Coefficient: 1 is hidden and -1 is just a minus.
pub fn co(n: f64) -> String { if n == 1.0 { "".into() } else if n == -1.0 { "-".into() } else { js(n) } }
/// Signed number continuing an expression.
pub fn sg(n: f64) -> String { if n == 0.0 { "".into() } else if n > 0.0 { "+".to_string() + &js(n) } else { "-".to_string() + &js(-n) } }
/// Signed coefficient continuing an expression.
pub fn sc(n: f64) -> String { if n == 0.0 { "".into() } else { (if n > 0.0 { "+" } else { "-" }).to_string() + &if n.abs() == 1.0 { String::new() } else { js(n.abs()) } } }
/// Polynomial from coefficients, highest power first. Valid both as LaTeX and as typed text.
pub fn poly(c: &[f64]) -> String { poly_in(c, "x") }
pub fn poly_in(c: &[f64], v: &str) -> String {
    let n = c.len() as i64 - 1; let mut o = String::new();
    for (i, &a) in c.iter().enumerate() {
        if a == 0.0 { continue; }
        let p = n - i as i64; let m = a.abs();
        o.push_str(if a < 0.0 { "-" } else if o.is_empty() { "" } else { "+" });
        if !(m == 1.0 && p != 0) { o.push_str(&nm(m)); }
        match p { 0 => {} 1 => o.push_str(v), p if p > 9 => o.push_str(&format!("{v}^{{{p}}}")), p => o.push_str(&format!("{v}^{p}")) }
    }
    if o.is_empty() { "0".into() } else { o }
}
/// sqrt(n) as [outside, inside].
pub fn surd(n: f64) -> [f64; 2] { let mut i = n.sqrt().floor(); while i > 1.0 { if n % (i * i) == 0.0 { return [i, n / (i * i)]; } i -= 1.0; } [1.0, n] }
#[allow(non_snake_case)]
pub fn surdTex(n: f64) -> String { let [a, b] = surd(n); if b == 1.0 { js(a) } else { format!("{}\\sqrt{{{}}}", co(a), js(b)) } }
#[allow(non_snake_case)]
pub fn isSq(n: f64) -> bool { n >= 0.0 && is_int(n.sqrt()) }
pub fn column(v: &[String]) -> String { format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", v.join("\\\\")) }
#[macro_export]
macro_rules! col { ($($x:expr),*) => { $crate::maths::column(&[$({ let mut s = String::new(); $crate::maths::Put::put(&$x, &mut s); s }),*]) } }
pub fn ijk(v: &[f64]) -> String {
    let mut o = String::new();
    for (n, &a) in v.iter().enumerate() { if a == 0.0 { continue; } o.push_str(if a < 0.0 { "-" } else if o.is_empty() { "" } else { "+" }); if a.abs() != 1.0 { o.push_str(&nm(a.abs())); } o.push_str(&format!("\\mathbf{{{}}}", ["i", "j", "k"][n])); }
    if o.is_empty() { "\\mathbf{0}".into() } else { o }
}
/// Multiples of pi: typed text and LaTeX.
pub fn pis(n: f64, d: f64) -> String { let g = gcd(n, d); let (n, d) = (n / g, d / g); if n == 0.0 { return "0".into(); } format!("{}pi{}", if n == 1.0 { String::new() } else { js(n) + "*" }, if d == 1.0 { String::new() } else { "/".to_string() + &js(d) }) }
pub fn pit(n: f64, d: f64) -> String { let g = gcd(n, d); let (n, d) = (n / g, d / g); if n == 0.0 { "0".into() } else if d == 1.0 { co(n) + "\\pi" } else { format!("{}\\frac{{{}\\pi}}{{{}}}", if n < 0.0 { "-" } else { "" }, if n.abs() == 1.0 { String::new() } else { js(n.abs()) }, js(d)) } }
pub fn esc(s: &str) -> String { let mut o = String::with_capacity(s.len()); for c in s.chars() { match c { '&' => o.push_str("&amp;"), '<' => o.push_str("&lt;"), '>' => o.push_str("&gt;"), '"' => o.push_str("&quot;"), c => o.push(c) } } o }

// ---------------------------------------------------------------- numerics
/// Real power, with exact results for whole-number powers.
pub fn pw(b: f64, e: f64) -> f64 { if is_int(e) && e.abs() <= 64.0 { let mut r = 1.0; for _ in 0..e.abs() as i32 { r *= b; } if e < 0.0 { 1.0 / r } else { r } } else { b.powf(e) } }
pub fn factorial(n: f64) -> f64 { if n < 0.0 || (n - rnd(n)).abs() > 1e-9 { return f64::NAN; } let (n, mut r, mut i) = (rnd(n), 1.0, 2.0); while i <= n { r *= i; i += 1.0; if r == f64::INFINITY { break; } } r }
#[allow(non_snake_case)]
pub fn nCr(n: f64, r: f64) -> f64 {
    if r.is_nan() || n.is_nan() { return f64::NAN; }
    if r < 0.0 || r > n { return 0.0; }
    let r = r.min(n - r); let (mut c, mut i) = (1.0, 1.0);
    while i <= r { c = c * (n - r + i) / i; i += 1.0; }
    if c.abs() > 1e15 || (n - rnd(n)).abs() >= 1e-12 { c } else { rnd(c) }
}
pub const DEG: f64 = 180.0 / PI;
pub fn dsin(x: f64) -> f64 { (x * PI / 180.0).sin() }
pub fn dcos(x: f64) -> f64 { (x * PI / 180.0).cos() }
pub fn dtan(x: f64) -> f64 { (x * PI / 180.0).tan() }
pub fn eq(a: f64, b: f64) -> bool { eq_tol(a, b, 1e-6) }
pub fn eq_tol(a: f64, b: f64, t: f64) -> bool { (a - b).abs() <= t * (1.0 + b.abs()) }

/// Simpson's rule.
pub fn integrate(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 { integrate_n(f, a, b, 2000.0) }
pub fn integrate_n(f: impl Fn(f64) -> f64, a: f64, b: f64, n: f64) -> f64 { let h = (b - a) / n; let mut s = f(a) + f(b); for i in 1..n as usize { s += f(a + i as f64 * h) * if i % 2 == 1 { 4.0 } else { 2.0 }; } s * h / 3.0 }
pub fn deriv(f: impl Fn(f64) -> f64, x: f64) -> f64 { deriv_h(f, x, 1e-4) }
pub fn deriv_h(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 { (8.0 * (f(x + h) - f(x - h)) - (f(x + 2.0 * h) - f(x - 2.0 * h))) / (12.0 * h) }
pub fn deriv2(f: impl Fn(f64) -> f64, x: f64) -> f64 { let h = 1e-3; (-f(x + 2.0 * h) + 16.0 * f(x + h) - 30.0 * f(x) + 16.0 * f(x - h) - f(x - 2.0 * h)) / (12.0 * h * h) }
pub fn bisect(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 { let (mut a, mut b) = (a, b); let mut fa = f(a); for _ in 0..200 { let m = (a + b) / 2.0; let fm = f(m); if fa * fm <= 0.0 { b = m; } else { a = m; fa = fm; } } (a + b) / 2.0 }
/// Every root in [a, b] where f changes sign (not asymptotes).
pub fn roots(f: impl Fn(f64) -> f64, a: f64, b: f64) -> Vec<f64> { roots_n(f, a, b, 4000.0) }
pub fn roots_n(f: impl Fn(f64) -> f64, a: f64, b: f64, n: f64) -> Vec<f64> {
    let mut out: Vec<f64> = vec![]; let (mut x0, mut y0) = (a, f(a));
    if y0 == 0.0 { out.push(a); }
    for i in 1..=n as usize {
        let x1 = a + (b - a) * i as f64 / n; let y1 = f(x1);
        if y1 == 0.0 { out.push(x1); }
        else if y0.is_finite() && y1.is_finite() && y0 * y1 < 0.0 { let r = bisect(&f, x0, x1); if f(r).abs() < 1e-3 * (1.0 + y0.abs().min(y1.abs()) * 10.0) { out.push(r); } }
        x0 = x1; y0 = y1;
    }
    let mut keep: Vec<f64> = vec![]; for (i, &r) in out.iter().enumerate() { if i == 0 || (r - out[i - 1]).abs() > 1e-7 { keep.push(r); } } keep
}
#[allow(non_snake_case)]
pub fn Phi(z: f64) -> f64 {
    if z < -38.0 { return 0.0; } if z > 38.0 { return 1.0; }
    let d = (-z * z / 2.0).exp() / (2.0 * PI).sqrt();
    if z.abs() < 4.0 { let (mut t, mut s) = (z, z); for k in 1..200 { t *= z * z / (2 * k + 1) as f64; s += t; if t.abs() < 1e-17 { break; } } return 0.5 + s * d; }
    let a = z.abs(); let mut c = 0.0; for k in (1..=80).rev() { c = k as f64 / (a + c); } let q = d / (a + c); if z > 0.0 { 1.0 - q } else { q }
}
#[allow(non_snake_case)]
pub fn invPhi(p: f64) -> f64 { bisect(|z| Phi(z) - p, -10.0, 10.0) }
#[allow(non_snake_case)]
pub fn normCdf(x: f64, m: f64, s: f64) -> f64 { Phi((x - m) / s) }
#[allow(non_snake_case)]
pub fn binPdf(n: f64, p: f64, k: f64) -> f64 { if k < 0.0 || k > n { 0.0 } else { nCr(n, k) * p.powf(k) * (1.0 - p).powf(n - k) } }
#[allow(non_snake_case)]
pub fn binCdf(n: f64, p: f64, k: f64) -> f64 { let (mut s, mut i) = (0.0, 0.0); while i <= k.min(n) { s += binPdf(n, p, i); i += 1.0; } f64::min(1.0, s) }
