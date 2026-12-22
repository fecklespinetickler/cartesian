//! Rounds for the newer minigames. ui/games.js plays them.
use crate::edition::FM;
use crate::expr::{texOf, val_str};
use crate::json::J;
use crate::maths::*;
use crate::mathml::mathml;
use std::f64::consts::PI;

const PI_100: &str = "31415926535897932384626433832795028841971693993751058209749445923078164062862089986280348253421170679";
const E_100: &str = "27182818284590452353602874713526624977572470936999595749669676277240766303535475945713821785251664274";

// ---------------------------------------------------------------- quick fire: sums to type the answer to
fn quick(r: &mut Rng, i: usize) -> (String, f64) {
    let hard = i / 6; let a = r.int(2.0, 9.0 + 2.0 * hard.min(5) as f64); let b = r.int(2.0, 9.0);
    match r.below(if FM { 14 } else { 12 }) {
        0 => (format!("{a}\\times {b}"), a * b), 1 => { let n = r.int(11.0, 30.0 + 10.0 * hard as f64); (format!("{n}+{}", a * b), n + a * b) } 2 => { let n = r.int(3.0, 40.0); (format!("{n}-{}", a * b), n - a * b) } 3 => (format!("{}\\div {b}", a * b), a),
        4 => { let n = r.int(3.0, 15.0); (format!("{n}^2"), n * n) } 5 => { let n = r.int(4.0, 15.0); (format!("\\sqrt{{{}}}", n * n), n) } 6 => { let (n, k) = r.pick(&[(2.0, 3.0), (2.0, 4.0), (2.0, 5.0), (3.0, 3.0), (2.0, 6.0), (4.0, 3.0), (5.0, 3.0), (2.0, 7.0), (3.0, 4.0), (10.0, 3.0)]); (format!("{n}^{k}"), pw(n, k)) }
        7 => { let (p, n) = (r.pick(&[10.0, 20.0, 25.0, 50.0, 75.0, 5.0]), 20.0 * r.int(1.0, 12.0)); (format!("{p}\\%\\text{{ of }}{n}"), p * n / 100.0) } 8 => { let (n, k) = r.pick(&[(2.0, 3.0), (2.0, 5.0), (3.0, 2.0), (3.0, 4.0), (5.0, 2.0), (10.0, 3.0), (2.0, 8.0), (4.0, 3.0)]); (format!("\\log_{{{n}}}{}", pw(n, k)), k) } 9 => { let n = r.int(4.0, 10.0); let k = r.pick(&[1.0, 2.0, 3.0]); (format!("\\binom{{{n}}}{{{k}}}"), nCr(n, k)) }
        10 => { let (n, p, q): (f64, f64, f64) = r.pick(&[(8.0, 2.0, 3.0), (27.0, 2.0, 3.0), (16.0, 3.0, 4.0), (4.0, 3.0, 2.0), (9.0, 3.0, 2.0), (32.0, 2.0, 5.0), (25.0, 3.0, 2.0), (64.0, 2.0, 3.0)]); (format!("{n}^{{\\frac{{{p}}}{{{q}}}}}"), rnd(n.powf(p / q))) } 11 => { let (c, x) = (r.int(1.0, 5.0), r.int(1.0, 5.0)); (format!("\\text{{gradient of }}{}x^2\\text{{ at }}x={x}", co(c)), 2.0 * c * x) }
        12 => { let (p, q, h) = r.pick(&[(3.0, 4.0, 5.0), (5.0, 12.0, 13.0), (8.0, 6.0, 10.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)]); (format!("|{p}+{q}\\mathrm{{i}}|"), h) } _ => { let (c, d) = (r.int(1.0, 6.0), r.int(1.0, 6.0)); (format!("\\det\\begin{{pmatrix}}{a}&{c}\\\\{d}&{b}\\end{{pmatrix}}"), a * b - c * d) }
    }
}
fn rapid(r: &mut Rng) -> J { let mut last = String::new(); J::Arr((0..70).map(|i| loop { let (t, a) = quick(r, i); if t != last { last = t.clone(); break obj! { "h" => mathml(&t), "a" => a }; } }).collect()) }

// ---------------------------------------------------------------- prime rain
pub fn prime(n: f64) -> bool { n > 1.0 && (2..).map(|k| k as f64).take_while(|k| k * k <= n).all(|k| n % k != 0.0) }
fn rain(r: &mut Rng) -> J {
    J::Arr((0..90).map(|i| { let top = 40.0 + 3.0 * i as f64; let want = r.next() < 0.45; loop { let n = r.int(2.0, top); if prime(n) != want { continue; } if !want && n > 30.0 && (n % 2.0 == 0.0 || n % 5.0 == 0.0) && r.next() < 0.75 { continue; } break obj! { "n" => n, "ok" => want }; } }).collect())
}

// ---------------------------------------------------------------- unit circle
fn dial(r: &mut Rng) -> J {
    let mut v: Vec<(String, f64)> = vec![];
    for d in [2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 12.0] { for n in 1..(2.0 * d) as i32 { let n = n as f64; if gcd(n, d) == 1.0 { v.push((pit(n, d), n * PI / d)); } } }
    for a in [35.0f64, 80.0, 100.0, 145.0, 160.0, 200.0, 215.0, 250.0, 285.0, 310.0, 340.0] { v.push((format!("{a}^\\circ"), a.to_radians())); }
    for a in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0] { v.push((format!("{a}\\text{{ radians}}"), a)); }
    for (t, a) in [("\\sin\\theta=\\frac{1}{2},\\;\\theta\\text{ obtuse}", 150.0f64), ("\\cos\\theta=\\frac{1}{2},\\;\\theta\\text{ reflex}", 300.0), ("\\tan\\theta=1,\\;\\theta\\text{ reflex}", 225.0), ("\\cos\\theta=-1", 180.0), ("\\sin\\theta=-1", 270.0), ("\\cos\\theta=-\\frac{\\sqrt{3}}{2},\\;\\theta\\text{ obtuse}", 150.0), ("\\sin\\theta=\\cos\\theta,\\;\\theta\\text{ acute}", 45.0), ("\\tan\\theta=-\\sqrt{3},\\;\\theta\\text{ obtuse}", 120.0)] { v.push((t.into(), a.to_radians())); }
    J::Arr(r.shuffle(v).into_iter().take(10).map(|(t, a)| obj! { "h" => mathml(&t), "a" => a }).collect())
}

// ---------------------------------------------------------------- level the hill: the height of a rectangle with the same area
fn level(r: &mut Rng) -> J {
    J::Arr((0..6).map(|_| loop {
        let (a, b, c, d, e) = (r.int(10.0, 26.0) / 10.0, r.int(3.0, 15.0) / 10.0, r.int(4.0, 14.0) / 10.0, r.int(0.0, 60.0) / 10.0, r.int(-3.0, 3.0) / 10.0);
        let f = move |x: f64| a + b * (c * x + d).sin() + e * x / 2.0 + 0.35 * (2.3 * x + d).cos(); let y: Vec<f64> = (0..=200).map(|i| f(i as f64 / 20.0 - 5.0)).collect();
        if fmin(&y) < 0.15 || fmax(&y) > 4.2 || fmax(&y) - fmin(&y) < 1.2 { continue; }
        let line: Vec<J> = y.iter().enumerate().map(|(i, y)| J::Arr(vec![J::Num(round(i as f64 / 20.0 - 5.0, 3.0)), J::Num(round(*y, 3.0))])).collect();
        break obj! { "pts" => J::Arr(vec![J::Arr(line)]), "m" => round(integrate(f, -5.0, 5.0) / 10.0, 4.0) };
    }).collect())
}

// ---------------------------------------------------------------- sequence snake
fn terms(k: usize, r: &mut Rng) -> (String, Vec<f64>) {
    let seq = |f: &dyn Fn(f64) -> f64| (1..9).map(|n| f(n as f64)).collect::<Vec<f64>>();
    match k {
        0 => { let (a, d) = (r.int(1.0, 12.0), r.int(3.0, 9.0)); (format!("Start at {a}, add {d} each time"), seq(&|n| a + d * (n - 1.0))) }
        1 => ("Square numbers".into(), seq(&|n| n * n)),
        2 => { let mut v = vec![1.0, 2.0]; while v.len() < 8 { v.push(v[v.len() - 1] + v[v.len() - 2]); } ("Fibonacci numbers, from 1, 2".into(), v) }
        3 => ("Prime numbers, in order".into(), (2..60).map(|n| n as f64).filter(|n| prime(*n)).take(8).collect()),
        4 => { let a = r.int(1.0, 5.0); (format!("Start at {a}, double each time"), seq(&|n| a * pw(2.0, n - 1.0))) }
        5 => ("Triangular numbers".into(), seq(&|n| n * (n + 1.0) / 2.0)),
        6 => ("Cube numbers".into(), seq(&|n| n * n * n)),
        7 => { let (a, d) = (r.int(40.0, 60.0), r.int(6.0, 13.0)); (format!("Start at {a}, take away {d} each time"), seq(&|n| a - d * (n - 1.0))) }
        8 => ("n² + 1, from n = 1".into(), seq(&|n| n * n + 1.0)),
        _ => ("Powers of 3, from 3".into(), seq(&|n| pw(3.0, n))),
    }
}
fn snake(r: &mut Rng) -> J {
    J::Arr((0..5).map(|k| { let pick = k + 5 * r.below(2); let (name, v) = terms(pick, r); let bad: Vec<f64> = v.iter().map(|x| loop { let y = x + r.nz(-4.0, 4.0); if !v.contains(&y) { break y; } }).collect(); obj! { "name" => name, "v" => v, "bad" => bad } }).collect())
}

// ---------------------------------------------------------------- vector golf: reach the hole with whole steps of the vectors you have
/// The fewest shots from the origin to `t`, staying on the green.
fn shots(v: &[[f64; 2]], t: [f64; 2]) -> Option<usize> {
    let mut seen = vec![[0.0, 0.0]]; let mut edge = seen.clone();
    for n in 1..=7 { let mut next = vec![]; for p in &edge { for d in v { let q: [f64; 2] = [p[0] + d[0], p[1] + d[1]]; if q[0].abs() > 5.0 || q[1].abs() > 4.0 || seen.contains(&q) { continue; } if q == t { return Some(n); } seen.push(q); next.push(q); } } edge = next; }
    None
}
fn golf(r: &mut Rng) -> J {
    J::Arr((0..6).map(|i| { let want = [2, 3, 3, 4, 4, 5][i]; loop {
        let v: Vec<[f64; 2]> = (0..3).map(|_| [r.int(-3.0, 3.0), r.int(-3.0, 3.0)]).collect(); let flat = |a: usize, b: usize| v[a][0] * v[b][1] == v[a][1] * v[b][0];
        if v.iter().any(|a| a[0].abs() + a[1].abs() < 2.0) || flat(0, 1) || flat(0, 2) || flat(1, 2) { continue; } let t = [r.int(-5.0, 5.0), r.int(-4.0, 4.0)]; if t == [0.0, 0.0] || shots(&v, t) != Some(want) { continue; }
        break obj! { "v" => J::Arr(v.iter().map(|a| J::Arr(vec![J::Num(a[0]), J::Num(a[1])])).collect()), "x" => t[0], "y" => t[1], "par" => want };
    } }).collect())
}

// ---------------------------------------------------------------- ballpark
fn ball(r: &mut Rng) -> J {
    let (a, b, c) = (r.int(11.0, 49.0), r.int(11.0, 49.0), r.int(2.0, 9.0)); let wave = r.pick(&["pi/5", "pi/7", "0.4", "1.2", "2"]);
    let mut v = vec![format!("{a}.{c}*{b}.{c}"), format!("√({})", r.int(20.0, 900.0)), format!("{}^3", r.int(5.0, 19.0)), format!("{}/0.{c}", a * 7.0), format!("e^{}", r.int(2.0, 6.0)), format!("2^{}", r.int(8.0, 15.0)), format!("{c}*√({})", r.int(20.0, 200.0)), format!("100ln({})", r.int(3.0, 60.0)), format!("1.0{}^{}", r.int(2.0, 7.0), r.int(10.0, 30.0)), format!("pi*{}^2", r.int(3.0, 20.0)), format!("100sin({wave})"), format!("{}!", r.int(5.0, 8.0)), format!("{}*{b}/{}", a * 10.0, r.int(11.0, 29.0))];
    if FM { v.push(format!("cosh({})", r.int(2.0, 5.0))); v.push(format!("100tanh(0.{c})")); }
    J::Arr(r.shuffle(v).into_iter().take(8).map(|s| { let a = val_str(&s); obj! { "h" => mathml(&texOf(&s)), "a" => a, "s" => sf(a, 4.0) } }).collect())
}

// ---------------------------------------------------------------- an eye for r
fn cloud(r: &mut Rng) -> J {
    J::Arr((0..8).map(|_| loop {
        let k = (r.next() * 2.0 - 1.0).clamp(-0.99, 0.99); let k = if r.next() < 0.3 { k.signum() * k.abs().sqrt() } else { k }; let n = r.pick(&[25, 40, 60]);
        let mut g = || { let (u, v) = (r.next().max(1e-9), r.next()); (-2.0 * u.ln()).sqrt() * (2.0 * PI * v).cos() }; let p: Vec<(f64, f64)> = (0..n).map(|_| { let (x, z) = (g(), g()); (x, k * x + (1.0 - k * k).sqrt() * z) }).collect(); if p.iter().any(|p| p.0.abs() > 2.7 || p.1.abs() > 2.7) { continue; }
        let m = |f: &dyn Fn(&(f64, f64)) -> f64| p.iter().map(f).sum::<f64>() / n as f64; let (mx, my) = (m(&|p| p.0), m(&|p| p.1)); let (sx, sy, xy) = (m(&|p| (p.0 - mx).powi(2)), m(&|p| (p.1 - my).powi(2)), m(&|p| (p.0 - mx) * (p.1 - my)));
        break obj! { "p" => J::Arr(p.iter().map(|p| J::Arr(vec![J::Num(round(p.0, 2.0)), J::Num(round(p.1, 2.0))])).collect()), "r" => round(xy / (sx * sy).sqrt(), 3.0) };
    }).collect())
}

// ---------------------------------------------------------------- which is bigger?
const SIZES: &[&str] = &["√(2)", "√(3)", "√(5)", "√(7)", "√(10)", "pi", "pi/2", "pi/3", "pi/4", "e", "e^2", "1/e", "ln(2)", "ln(3)", "ln(5)", "ln(10)", "sin(pi/6)", "sin(pi/3)", "cos(pi/4)", "tan(pi/3)", "tan(pi/6)", "cos(pi)", "sin(1)", "cos(1)", "sin(2)", "tan(1)", "log(50)", "log(2)", "log(5)", "2^0.5", "2^1.5", "3^0.5", "8^(1/3)", "9/4", "5/3", "7/8", "3/7", "2/3", "0.7", "1.4", "1.7", "2^(-2)", "3^(-1)", "0.3^2", "0.5^3", "22/7", "pi^2", "4!", "3^3", "2^5", "5^2", "√(50)", "2√(3)", "3√(2)", "√(2)+√(3)", "e^0.5", "e^(-1)", "9^(1/3)", "1/√(2)", "1/√(3)"];
fn bigger(r: &mut Rng) -> J {
    let v: Vec<(&str, f64)> = SIZES.iter().map(|s| (*s, val_str(s))).collect();
    J::Arr((0..70).map(|i| loop { let (a, b) = (r.pick(&v), r.pick(&v)); let gap = (a.1 - b.1).abs(); let most = if i < 10 { 9.0 } else { 1.6 }; if gap < 0.02 || gap > most { continue; } break obj! { "a" => mathml(&texOf(a.0)), "b" => mathml(&texOf(b.0)), "ok" => if a.1 > b.1 { 0 } else { 1 }, "why" => format!("{} and {}", sf(a.1, 3.0), sf(b.1, 3.0)) }; }).collect())
}

// ---------------------------------------------------------------- hidden equation: a true sum, eight signs long
fn guess(r: &mut Rng) -> J {
    loop {
        let (a, b, c) = (r.int(1.0, 99.0), r.int(1.0, 99.0), r.int(1.0, 99.0));
        let (s, v) = match r.below(8) { 0 => (format!("{a}+{b}"), a + b), 1 => (format!("{a}-{b}"), a - b), 2 => (format!("{a}*{b}"), a * b), 3 => (format!("{}/{b}", a * b), a), 4 => (format!("{a}+{b}*{c}"), a + b * c), 5 => (format!("{a}*{b}-{c}"), a * b - c), 6 => (format!("{a}+{b}-{c}"), a + b - c), _ => (format!("{a}*{b}+{c}"), a * b + c) };
        let t = format!("{s}={v}"); if v >= 0.0 && t.len() == 8 { return obj! { "eq" => t }; }
    }
}

// ---------------------------------------------------------------- lights out
fn press(on: &mut [bool], n: usize, i: usize) { for j in 0..n * n { if (i % n).abs_diff(j % n) + (i / n).abs_diff(j / n) < 2 { on[j] = !on[j]; } } }
fn lights(r: &mut Rng) -> J {
    J::Arr([(3, 3), (3, 4), (4, 5)].iter().map(|&(n, k)| loop {
        let mut on = vec![false; n * n]; for i in r.shuffle((0..n * n).collect::<Vec<usize>>()).into_iter().take(k) { press(&mut on, n, i); }
        if on.iter().filter(|x| **x).count() > 2 { break obj! { "n" => n as f64, "par" => k as f64, "on" => on.iter().map(|x| J::Bool(*x)).collect::<Vec<_>>() }; }
    }).collect())
}

/// A fresh round of one of the newer games.
pub fn deal(k: &str, r: &mut Rng) -> Option<J> {
    Some(match k {
        "rapid" => rapid(r), "rain" => rain(r), "dial" => dial(r), "level" => level(r), "snake" => snake(r), "golf" => golf(r), "ball" => ball(r), "cloud" => cloud(r), "bigger" => bigger(r), "guess" => guess(r), "lights" => lights(r),
        "merge" => obj! { "goal" => 2048.0 }, "hanoi" => obj! { "n" => 5.0 }, "digits" => if FM && r.bool() { obj! { "name" => "e", "d" => E_100 } } else { obj! { "name" => "π", "d" => PI_100 } },
        _ => return None,
    })
}

#[cfg(test)]
pub fn check() {
    let digits = |x: f64| format!("{x:.15}").replace('.', "")[..14].to_string(); assert!(PI_100.starts_with(&digits(PI))); assert!(E_100.starts_with(&digits(std::f64::consts::E))); assert_eq!((PI_100.len(), E_100.len()), (101, 101));
    assert!(prime(97.0) && !prime(91.0) && !prime(1.0) && prime(2.0));
    for seed in 0..40 {
        let mut r = Rng::new(seed);
        for x in rapid(&mut r).arr() { assert!(is_int(x.get("a").n() * 2.0), "{}", x.text()); } for x in ball(&mut r).arr() { assert!(x.get("a").n().is_finite() && x.get("a").n() > 0.0, "{}", x.text()); } for x in cloud(&mut r).arr() { assert!(x.get("r").n().abs() <= 1.0); }
        let g = guess(&mut r); let e = g.get("eq").s(); let (l, v) = e.split_once('=').unwrap(); assert!(eq(val_str(l), val_str(v)), "{e}"); for x in level(&mut r).arr() { assert!((0.1..4.3).contains(&x.get("m").n())); }
        for x in snake(&mut r).arr() { assert_eq!((x.get("v").arr().len(), x.get("bad").arr().len()), (8, 8)); } for x in dial(&mut r).arr() { assert!((0.0..6.4).contains(&x.get("a").n())); }
    }
}
