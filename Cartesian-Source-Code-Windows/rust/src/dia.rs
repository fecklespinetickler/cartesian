//! Question diagrams, as inline SVG coloured by the app's theme.
use crate::maths::{esc, sgn};
use std::f64::consts::{FRAC_PI_2, PI};

fn wrap(w: f64, h: f64, body: String, title: &str) -> String { format!("<svg class=\"dia\" viewBox=\"0 0 {w:.0} {h:.0}\" style=\"max-width:{w:.0}px\" role=\"img\" aria-label=\"{title}\">{body}</svg>") }
fn txt(x: f64, y: f64, s: &str, o: &str) -> String { format!("<text x=\"{x:.1}\" y=\"{y:.1}\" {o}>{}</text>", esc(s)) }
fn ln(a: f64, b: f64, c: f64, d: f64, cls: &str) -> String { format!("<line x1=\"{a:.1}\" y1=\"{b:.1}\" x2=\"{c:.1}\" y2=\"{d:.1}\" class=\"{cls}\"/>") }
fn path(d: &str, cls: &str) -> String { format!("<path d=\"{d}\" class=\"{cls}\"/>") }
const MID: &str = "text-anchor=\"middle\"";
const IT: &str = "class=\"it\"";
const MIT: &str = "text-anchor=\"middle\" class=\"it\"";

/// Table with headings in the first row and first column.
pub fn table(rows: &[Vec<String>]) -> String {
    "<table class=\"qt\">".to_string() + &rows.iter().enumerate().map(|(i, r)| "<tr>".to_string() + &r.iter().enumerate().map(|(j, c)| { let t = if i > 0 && j > 0 { "td" } else { "th" }; format!("<{t}>{c}</{t}>") }).collect::<String>() + "</tr>").collect::<String>() + "</table>"
}

/// Table row: a heading and its values.
pub fn row<T: crate::maths::Put>(head: &str, v: &[T]) -> Vec<String> { std::iter::once(head.to_string()).chain(v.iter().map(|x| { let mut s = String::new(); x.put(&mut s); s })).collect() }

type Fun<'a> = &'a dyn Fn(f64) -> f64;
pub struct Curve<'a> { x: [f64; 2], y: [f64; 2], marks: Vec<(f64, f64, String)>, label: Option<(String, f64, f64)>, shade: Option<(Fun<'a>, Fun<'a>, f64, f64)> }
impl<'a> Curve<'a> {
    pub fn new(x: [f64; 2], y: [f64; 2]) -> Curve<'a> { Curve { x, y, marks: vec![], label: None, shade: None } }
    pub fn marks(mut self, m: Vec<(f64, f64, String)>) -> Self { self.marks = m; self }
    pub fn label(mut self, s: &str, x: f64, y: f64) -> Self { self.label = Some((s.into(), x, y)); self }
    pub fn shade(mut self, f: Fun<'a>, g: Fun<'a>, a: f64, c: f64) -> Self { self.shade = Some((f, g, a, c)); self }
}
pub fn curve(fs: &[Fun], o: Curve) -> String {
    let (w, h, p) = (380.0, 250.0, 12.0); let ([x0, x1], [y0, y1]) = (o.x, o.y);
    let px = |x: f64| p + (x - x0) / (x1 - x0) * (w - 2.0 * p); let py = |y: f64| h - p - (y - y0) / (y1 - y0) * (h - 2.0 * p);
    let mut b = String::new();
    if let Some((f, g, a, c)) = o.shade {
        let mut s = String::new(); let at = |i: i32| a + (c - a) * i as f64 / 80.0;
        for i in 0..=80 { let x = at(i); s += &format!("{}{:.1} {:.1}", if i > 0 { 'L' } else { 'M' }, px(x), py(f(x))); }
        for i in (0..=80).rev() { let x = at(i); s += &format!("L{:.1} {:.1}", px(x), py(g(x))); }
        b += &path(&(s + "Z"), "shade");
    }
    let (ox, oy) = (px(0.0).clamp(p, w - p), py(0.0).clamp(p, h - p));
    b += &(ln(p, oy, w - p, oy, "ax") + &ln(ox, h - p, ox, p, "ax") + &txt(w - p - 4.0, oy - 6.0, "x", IT) + &txt(ox + 7.0, p + 8.0, "y", IT) + &txt(ox - 12.0, oy + 15.0, "O", IT));
    for f in fs {
        let (mut s, mut pen) = (String::new(), false);
        for i in 0..=240 { let x = x0 + (x1 - x0) * i as f64 / 240.0; let y = f(x); if !y.is_finite() || y > y1 + (y1 - y0) * 0.02 || y < y0 - (y1 - y0) * 0.02 { pen = false; continue; } s += &format!("{}{:.1} {:.1}", if pen { 'L' } else { 'M' }, px(x), py(y)); pen = true; }
        b += &path(&s, "cv");
    }
    for (x, y, l) in &o.marks { b += &(format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" class=\"dot\"/>", px(*x), py(*y)) + &txt(px(*x), py(*y) + 17.0, &l.replacen('-', "−", 1), MID)); }
    if let Some((l, x, y)) = &o.label { b += &txt(px(*x), py(*y) + 5.0, l, MIT); }
    wrap(w, h, b, "Graph of the curve")
}
/// A network: named nodes at (x, y) on a grid, and arcs between them with their labels. Arrows when `way`.
pub fn net(nodes: &[(&str, f64, f64)], arcs: &[(usize, usize, String)], way: bool) -> String {
    let (w, h) = (nodes.iter().map(|n| n.1).fold(0.0, f64::max), nodes.iter().map(|n| n.2).fold(0.0, f64::max)); let k = (330.0 / w).min(70.0); let p = |i: usize| (30.0 + nodes[i].1 * k, 28.0 + nodes[i].2 * k.min(62.0)); let mut b = String::new();
    for (i, j, _) in arcs { let ((a, c), (d, e)) = (p(*i), p(*j)); b += &ln(a, c, d, e, "thin"); if way { let l = (d - a).hypot(e - c); let (u, v) = ((d - a) / l, (e - c) / l); let (x, y) = (d - u * 16.0, e - v * 16.0); b += &path(&format!("M{:.1} {:.1}L{x:.1} {y:.1}L{:.1} {:.1}", x - 8.0 * u - 4.5 * v, y - 8.0 * v + 4.5 * u, x - 8.0 * u + 4.5 * v, y - 8.0 * v - 4.5 * u), "thin"); } }
    for (i, j, l) in arcs { if l.is_empty() { continue; } let ((a, c), (d, e)) = (p(*i), p(*j)); let t = 0.5 + if (i + j) % 3 == 0 { 0.07 } else { -0.05 }; let (x, y) = (a + (d - a) * t, c + (e - c) * t); let r = 5.0 + 4.0 * l.chars().count() as f64; b += &format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"17\" rx=\"4\" class=\"gap\"/>", x - r, y - 9.0, 2.0 * r); b += &txt(x, y + 5.0, l, MID); }
    for (i, n) in nodes.iter().enumerate() { let (x, y) = p(i); b += &(format!("<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"12\" class=\"node\"/>") + &txt(x, y + 5.0, n.0, MID)); } wrap(w * k + 60.0, h * k.min(62.0) + 56.0, b, "Network")
}
/// An Argand diagram from -r to r: points, circles (centre, radius), half-lines (start, angle) and full lines (point, angle).
pub fn argand(r: f64, pts: &[(f64, f64, &str)], circles: &[(f64, f64, f64)], rays: &[(f64, f64, f64)], full: &[(f64, f64, f64)]) -> String {
    let k = 120.0 / r; let (x, y) = (|a: f64| 140.0 + a * k, |b: f64| 135.0 - b * k); let mut b = ln(12.0, 135.0, 268.0, 135.0, "ax") + &ln(140.0, 263.0, 140.0, 8.0, "ax") + &txt(250.0, 128.0, "Re", "") + &txt(146.0, 18.0, "Im", "") + &txt(126.0, 150.0, "O", IT);
    for (a, c, q) in circles { b += &format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" class=\"cv\"/>", x(*a), y(*c), q * k); } let far = 3.0 * r; let clip = |a: f64, c: f64, t: f64| { let (u, v) = (t.cos(), t.sin()); let mut s = far; for (o, d) in [(a, u), (c, v)] { if d.abs() > 1e-9 { s = s.min(((d.signum() * r * 1.02) - o) / d); } } (a + u * s, c + v * s) };
    for (a, c, t) in rays { let e = clip(*a, *c, *t); b += &ln(x(*a), y(*c), x(e.0), y(e.1), "cv"); } for (a, c, t) in full { let (e, f) = (clip(*a, *c, *t), clip(*a, *c, *t + PI)); b += &ln(x(f.0), y(f.1), x(e.0), y(e.1), "cv"); }
    for (a, c, l) in pts { b += &(format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3.5\" class=\"dot\"/>", x(*a), y(*c)) + &txt(x(*a) + if *a < 0.0 { -8.0 } else { 8.0 }, y(*c) - 6.0, l, if *a < 0.0 { "text-anchor=\"end\"" } else { "" })); } wrap(280.0, 270.0, b, "Argand diagram")
}
/// A polar curve r = f(θ) for θ from a to b, with the initial line.
pub fn polar(f: Fun, a: f64, c: f64) -> String {
    let p: Vec<(f64, f64)> = (0..=240).map(|i| { let t = a + (c - a) * i as f64 / 240.0; let r = f(t).max(0.0); (r * t.cos(), r * t.sin()) }).collect(); let lo = |g: &dyn Fn(&(f64, f64)) -> f64| p.iter().map(g).fold(0.0, f64::min); let hi = |g: &dyn Fn(&(f64, f64)) -> f64| p.iter().map(g).fold(0.0, f64::max);
    let (x0, x1, y0, y1) = (lo(&|q| q.0), hi(&|q| q.0), lo(&|q| q.1), hi(&|q| q.1)); let k = (270.0 / (x1 - x0)).min(190.0 / (y1 - y0).max(1e-9)); let (x, y) = (|a: f64| 24.0 + (a - x0) * k, |b: f64| 20.0 + (y1 - b) * k); let w = (x1 - x0) * k + 100.0;
    let s = p.iter().enumerate().map(|(i, q)| format!("{}{:.1} {:.1}", if i > 0 { 'L' } else { 'M' }, x(q.0), y(q.1))).collect::<String>(); wrap(w, (y1 - y0) * k + 44.0, ln(x(0.0), y(0.0), w - 8.0, y(0.0), "ax") + &path(&s, "cv") + &txt(x(0.0) - 11.0, y(0.0) + 15.0, "O", IT) + &txt(w - 66.0, y(0.0) + 17.0, "initial line", "class=\"tiny\""), "Polar curve")
}
pub fn poly<S: AsRef<str>>(pts: &[[f64; 2]], names: &[S], sides: &[String], angle: Option<(usize, String)>) -> String {
    let lo = |k: usize| pts.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min); let hi = |k: usize| pts.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    let (w, h) = (hi(0) - lo(0), hi(1) - lo(1)); let k = (280.0 / w).min(170.0 / h); let n = pts.len();
    let p: Vec<[f64; 2]> = pts.iter().map(|q| [40.0 + (q[0] - lo(0)) * k, 30.0 + (hi(1) - q[1]) * k]).collect();
    let (cx, cy) = (p.iter().map(|q| q[0]).sum::<f64>() / n as f64, p.iter().map(|q| q[1]).sum::<f64>() / n as f64);
    let out = |x: f64, y: f64, d: f64| { let l = (x - cx).hypot(y - cy).max(1e-9); (x + (x - cx) / l * d, y + (y - cy) / l * d + 5.0) };
    let mut b = path(&format!("M{}Z", p.iter().map(|q| format!("{:.1} {:.1}", q[0], q[1])).collect::<Vec<_>>().join("L")), "cv");
    for i in 0..n { let (x, y) = out(p[i][0], p[i][1], 15.0); b += &txt(x, y, names[i].as_ref(), MIT); let q = p[(i + 1) % n]; if let Some(s) = sides.get(i).filter(|s| !s.is_empty()) { let (x, y) = out((p[i][0] + q[0]) / 2.0, (p[i][1] + q[1]) / 2.0, 20.0); b += &txt(x, y, s, MID); } }
    if let Some((i, l)) = angle {
        let q = p[i]; let u = |v: [f64; 2]| { let d = (v[0] - q[0]).hypot(v[1] - q[1]); [(v[0] - q[0]) / d, (v[1] - q[1]) / d] }; let (a, c) = (u(p[(i + 1) % n]), u(p[(i + n - 1) % n])); let m = [a[0] + c[0], a[1] + c[1]]; let d = m[0].hypot(m[1]).max(1e-9);
        b += &(path(&format!("M{:.1} {:.1}A22 22 0 0 0 {:.1} {:.1}", q[0] + a[0] * 22.0, q[1] + a[1] * 22.0, q[0] + c[0] * 22.0, q[1] + c[1] * 22.0), "thin") + &txt(q[0] + m[0] / d * 42.0, q[1] + m[1] / d * 42.0 + 5.0, &l, MID));
    }
    wrap(w * k + 80.0, h * k + 60.0, b, "Triangle, not to scale")
}
pub fn sector(th: f64, rl: &str, al: &str) -> String {
    let r = 120.0; let (a0, a1) = (FRAC_PI_2 - th / 2.0, FRAC_PI_2 + th / 2.0); let (cx, cy) = (150.0, if th > PI * 0.6 { 150.0 } else { 145.0 });
    let p = |a: f64| (cx + r * a.cos(), cy - r * a.sin()); let (a, b) = (p(a0), p(a1)); let big = if th > PI { 1 } else { 0 };
    wrap(300.0, 175.0 + (-a0.sin() * r).max(0.0), path(&format!("M{:.1},{:.1}A{r} {r} 0 {big} 1 {:.1},{:.1}Z", b.0, b.1, a.0, a.1), "shade") + &path(&format!("M{cx} {cy}L{:.1},{:.1}A{r} {r} 0 {big} 1 {:.1},{:.1}ZM{:.1},{:.1}L{:.1},{:.1}", b.0, b.1, a.0, a.1, b.0, b.1, a.0, a.1), "cv")
        + &txt(cx, cy + 17.0, "O", MIT) + &txt(b.0 - 14.0, b.1, "A", IT) + &txt(a.0 + 6.0, a.1, "B", IT) + &txt(cx, cy - (0.6 * r).min(32.0 / (th.min(3.0) / 2.0).tan()).max(26.0), al, MID) + &txt((cx + a.0) / 2.0 + 10.0, (cy + a.1) / 2.0 + 12.0, rl, ""), "Sector of a circle")
}
pub fn vt(pts: &[[f64; 2]], vl: &str, labs: &[String]) -> String {
    let tm = pts[pts.len() - 1][0]; let vm = pts.iter().map(|p| p[1]).fold(0.0, f64::max); let x = |t: f64| 45.0 + t / tm * 300.0; let y = |v: f64| 160.0 - v / vm * 115.0;
    let mut b = ln(45.0, 160.0, 375.0, 160.0, "ax") + &ln(45.0, 160.0, 45.0, 18.0, "ax") + &txt(45.0, 13.0, "v (m s⁻¹)", MID) + &txt(378.0, 178.0, "t (s)", "text-anchor=\"end\"") + &txt(32.0, 174.0, "O", IT) + &ln(45.0, y(vm), x(pts[1][0]), y(vm), "dash") + &txt(38.0, y(vm) + 5.0, vl, "text-anchor=\"end\"");
    b += &path(&format!("M{}", pts.iter().map(|p| format!("{:.1} {:.1}", x(p[0]), y(p[1]))).collect::<Vec<_>>().join("L")), "cv");
    for (i, l) in labs.iter().enumerate() { let (a, c) = (x(pts[i][0]), x(pts[i + 1][0])); b += &(ln(c, 160.0, c, y(pts[i + 1][1]), "dash") + &txt((a + c) / 2.0, 176.0, l, if l == "T" { MIT } else { MID })); }
    wrap(390.0, 186.0, b, "Velocity–time graph")
}
fn rect(x: f64, y: f64, w: f64, h: f64) -> String { format!("<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{w:.1}\" height=\"{h:.1}\" class=\"body\"/>") }
pub fn pulley(l: &str, r: &str) -> String {
    wrap(200.0, 180.0, ln(60.0, 10.0, 140.0, 10.0, "ax") + &ln(100.0, 10.0, 100.0, 40.0, "thin") + "<circle cx=\"100\" cy=\"42\" r=\"26\" class=\"cv\"/>" + &ln(74.0, 42.0, 74.0, 120.0, "") + &ln(126.0, 42.0, 126.0, 120.0, "") + &rect(56.0, 120.0, 36.0, 30.0) + &rect(108.0, 120.0, 36.0, 30.0) + &txt(74.0, 140.0, "P", MIT) + &txt(126.0, 140.0, "Q", MIT) + &txt(74.0, 168.0, l, MID) + &txt(126.0, 168.0, r, MID), "Two particles over a pulley")
}
pub fn slope(tn: f64, l: &str, hang: bool) -> String {
    let base = 230.0; let h = f64::min(170.0, base * tn); let b0 = h / tn; let (x0, y0, a) = (20.0, h + 45.0, tn.atan()); let (px, py) = (x0 + b0 * 0.5, y0 - h * 0.5); let (tx, ty) = (x0 + b0, y0 - h);
    let mut b = path(&format!("M{x0} {y0:.1}L{tx:.1} {y0:.1}L{tx:.1} {ty:.1}Z"), "cv") + &format!("<g transform=\"translate({px:.1} {py:.1}) rotate({:.2})\"><rect x=\"-20\" y=\"-26\" width=\"40\" height=\"26\" class=\"body\"/>{}<text x=\"0\" y=\"-8\" text-anchor=\"middle\"{}>{l}</text></g>", -a.to_degrees(), if hang { ln(20.0, -13.0, (tx - px).hypot(ty - py) + 16.0, -13.0, "") } else { String::new() }, if hang { " class=\"it\"" } else { "" }) + &path(&format!("M{} {y0:.1}A38 38 0 0 0 {:.1} {:.1}", x0 + 38.0, x0 + 38.0 * a.cos(), y0 - 38.0 * a.sin()), "thin") + &txt(x0 + 46.0, y0 - 10.0, "α", IT);
    let (cx, cy) = (tx + 16.0 * a.cos() - 4.0 * a.sin(), ty - 16.0 * a.sin() - 4.0 * a.cos()); let sx = cx + 9.0;
    if hang { b += &(ln(tx, ty, cx, cy, "") + &format!("<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"9\" class=\"cv\"/>") + &ln(sx, cy, sx, ty + h * 0.55, "") + &rect(sx - 14.0, ty + h * 0.55, 28.0, 28.0) + &txt(sx, ty + h * 0.55 + 19.0, "B", MIT)); }
    wrap(b0 + if hang { 90.0 } else { 50.0 }, y0 + 10.0, b, "Inclined plane")
}
/// Beam from A to B. Items are (distance from A, 's' support / 'l' load from above / other force below, label).
pub fn beam(len: f64, items: &[(f64, char, String)]) -> String {
    let x = |d: f64| 30.0 + d / len * 320.0; let mut b = rect(30.0, 70.0, 320.0, 10.0) + &txt(22.0, 80.0, "A", "text-anchor=\"end\" class=\"it\"") + &txt(358.0, 80.0, "B", IT);
    for (d, k, l) in items {
        let d = x(*d);
        if *k == 's' { b += &(path(&format!("M{d:.1} 80l-10 18h20Z"), "body") + &txt(d, 114.0, l, MIT)); }
        else { let up = *k == 'l'; b += &(ln(d, if up { 30.0 } else { 80.0 }, d, if up { 66.0 } else { 126.0 }, "") + &path(&format!("M{d:.1} {}l-4 -8h8Z", if up { 70 } else { 130 }), "dot") + &txt(d + if up { 0.0 } else { 6.0 }, if up { 24.0 } else { 142.0 }, l, if up { MID } else { "" })); }
    }
    wrap(385.0, 150.0, b, "Beam on two supports")
}
pub fn ladder(deg: f64) -> String {
    let a = deg.to_radians(); let (l, x, y) = (195.0, 60.0, 215.0); let (bx, by) = (x + l * a.cos(), y - l * a.sin());
    wrap(bx + 70.0, 235.0, ln(15.0, y, bx, y, "ax") + &ln(bx, y, bx, 12.0, "ax") + &path(&format!("M{x} {y}L{bx:.1} {by:.1}"), "cv") + &path(&format!("M{} {y}A28 28 0 0 0 {:.1} {:.1}", x + 28.0, x + 28.0 * a.cos(), y - 28.0 * a.sin()), "thin") + &txt(x + 34.0, y - 8.0, &format!("{deg}°"), "") + &txt(x - 5.0, y + 16.0, "A", IT) + &txt(bx + 8.0, by + 4.0, "B", IT), "Ladder against a wall")
}

// ---------------------------------------------------------------- newer diagrams
/// Inequality region: lines as (a, b, c) for ax + by = c, shading the region where every test holds.
pub fn region(x: [f64; 2], y: [f64; 2], curves: &[(Fun, bool, &str)], inside: &dyn Fn(f64, f64) -> bool) -> String {
    let (w, h, p) = (380.0, 280.0, 12.0); let px = |v: f64| p + (v - x[0]) / (x[1] - x[0]) * (w - 2.0 * p); let py = |v: f64| h - p - (v - y[0]) / (y[1] - y[0]) * (h - 2.0 * p); let mut b = String::new();
    let n = 178; for i in 0..n { let v = x[0] + (x[1] - x[0]) * (i as f64 + 0.5) / n as f64; let (mut st, mut s) = (None, String::new()); for j in 0..=240 { let u = y[0] + (y[1] - y[0]) * j as f64 / 240.0; let on = j < 240 && inside(v, u); if on && st.is_none() { st = Some(u); } if !on { if let Some(a) = st.take() { s += &format!("M{:.1} {:.1}V{:.1}", px(v), py(a), py(u)); } } } if !s.is_empty() { b += &path(&s, "fill"); } }
    let (ox, oy) = (px(0.0).clamp(p, w - p), py(0.0).clamp(p, h - p)); b += &(ln(p, oy, w - p, oy, "ax") + &ln(ox, h - p, ox, p, "ax") + &txt(w - p - 4.0, oy - 6.0, "x", IT) + &txt(ox + 7.0, p + 8.0, "y", IT) + &txt(ox - 12.0, oy + 15.0, "O", IT));
    for (f, dash, l) in curves { let (mut s, mut last) = (String::new(), None); for i in 0..=240 { let v = x[0] + (x[1] - x[0]) * i as f64 / 240.0; let u = f(v); if u < y[0] || u > y[1] { continue; } s += &format!("{}{:.1} {:.1}", if s.is_empty() { 'M' } else { 'L' }, px(v), py(u)); last = Some((px(v), py(u))); } b += &path(&s, if *dash { "cv dashed" } else { "cv" }); if let Some((a, c)) = last { b += &txt((a - 8.0).min(w - 16.0), (c - 8.0).max(22.0), l, "text-anchor=\"end\""); } }
    wrap(w, h, b, "Region on a graph")
}
/// Box plots on a shared scale: (label, min, lower quartile, median, upper quartile, max, outliers).
pub fn boxes(lo: f64, hi: f64, step: f64, plots: &[(&str, [f64; 5], Vec<f64>)], unit: &str) -> String {
    let x = |v: f64| 60.0 + (v - lo) / (hi - lo) * 300.0; let n = plots.len() as f64; let base = 20.0 + n * 46.0; let mut b = String::new();
    for (i, (l, q, out)) in plots.iter().enumerate() {
        let y = 34.0 + i as f64 * 46.0; let v: Vec<f64> = q.iter().map(|a| x(*a)).collect();
        b += &(txt(8.0, y + 5.0, l, IT) + &ln(v[0], y, v[1], y, "") + &ln(v[3], y, v[4], y, "") + &ln(v[0], y - 7.0, v[0], y + 7.0, "") + &ln(v[4], y - 7.0, v[4], y + 7.0, "") + &rect(v[1], y - 13.0, v[3] - v[1], 26.0) + &ln(v[2], y - 13.0, v[2], y + 13.0, "thick"));
        for o in out { let a = x(*o); b += &path(&format!("M{:.1} {:.1}l8 8m0 -8l-8 8", a - 4.0, y - 4.0), "thin"); }
    }
    b += &ln(x(lo), base, x(hi), base, "ax"); let mut v = lo; while v <= hi + 1e-9 { b += &(ln(x(v), base, x(v), base + 5.0, "ax") + &txt(x(v), base + 19.0, &crate::maths::nm(v), MID)); v += step; }
    b += &txt(210.0, base + 37.0, unit, MID); wrap(390.0, base + 45.0, b, "Box plot")
}
/// Axes with a grid, used for histograms and cumulative frequency curves.
fn axes(xs: (f64, f64, f64), ys: (f64, f64, f64), xl: &str, yl: &str) -> (String, impl Fn(f64) -> f64, impl Fn(f64) -> f64) {
    let px = move |v: f64| 50.0 + (v - xs.0) / (xs.1 - xs.0) * 310.0; let py = move |v: f64| 215.0 - (v - ys.0) / (ys.1 - ys.0) * 185.0; let mut b = String::new();
    let mut v = xs.0; while v <= xs.1 + 1e-9 { b += &(ln(px(v), 215.0, px(v), 30.0, "grid") + &txt(px(v), 231.0, &crate::maths::nm(v), MID)); v += xs.2; }
    let mut v = ys.0; while v <= ys.1 + 1e-9 { b += &(ln(50.0, py(v), 360.0, py(v), "grid") + &txt(44.0, py(v) + 4.0, &crate::maths::nm(v), "text-anchor=\"end\"")); v += ys.2; }
    (b + &ln(50.0, 215.0, 360.0, 215.0, "ax") + &ln(50.0, 215.0, 50.0, 30.0, "ax") + &txt(205.0, 249.0, xl, MID) + &txt(8.0, 18.0, yl, ""), px, py)
}
/// Bars are (from, to, frequency density).
pub fn histogram(xs: (f64, f64, f64), ys: (f64, f64, f64), bars: &[(f64, f64, f64)], xl: &str) -> String { let (mut b, x, y) = axes(xs, ys, xl, "Frequency density"); for (l, r, d) in bars { b += &rect(x(*l), y(*d), x(*r) - x(*l), y(0.0) - y(*d)); } wrap(375.0, 256.0, b, "Histogram") }
pub fn cumulative(xs: (f64, f64, f64), ys: (f64, f64, f64), pts: &[[f64; 2]], xl: &str) -> String { let (mut b, x, y) = axes(xs, ys, xl, "Cumulative frequency"); b += &path(&format!("M{}", pts.iter().map(|p| format!("{:.1} {:.1}", x(p[0]), y(p[1]))).collect::<Vec<_>>().join("L")), "cv"); for p in pts { b += &format!("<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"2.6\" class=\"dot\"/>", x(p[0]), y(p[1])); } wrap(375.0, 256.0, b, "Cumulative frequency diagram") }
pub fn scatter(xs: (f64, f64, f64), ys: (f64, f64, f64), pts: &[[f64; 2]], xl: &str, yl: &str) -> String { let (mut b, x, y) = axes(xs, ys, xl, yl); for p in pts { b += &path(&format!("M{:.1} {:.1}l7 7m0 -7l-7 7", x(p[0]) - 3.5, y(p[1]) - 3.5), "thin"); } wrap(375.0, 256.0, b, "Scatter diagram") }
/// Two-set Venn diagram: only A, both, only B, neither.
pub fn venn(names: [&str; 2], v: [&str; 4]) -> String { wrap(300.0, 170.0, "<rect x=\"8\" y=\"8\" width=\"284\" height=\"154\" class=\"cv\"/><circle cx=\"118\" cy=\"88\" r=\"56\" class=\"cv\"/><circle cx=\"182\" cy=\"88\" r=\"56\" class=\"cv\"/>".to_string() + &txt(72.0, 36.0, names[0], IT) + &txt(222.0, 36.0, names[1], IT) + &txt(90.0, 93.0, v[0], MID) + &txt(150.0, 93.0, v[1], MID) + &txt(210.0, 93.0, v[2], MID) + &txt(270.0, 150.0, v[3], MID), "Venn diagram") }
/// Two-stage tree diagram. Each branch is (name, probability); `second` gives the branches after each first one.
pub fn tree(first: &[(String, String)], second: &[Vec<(String, String)>]) -> String {
    let rows: usize = second.iter().map(|s| s.len()).sum(); let h = rows as f64 * 40.0 + 16.0; let (mut b, mut r) = (String::new(), 0.0);
    for (i, (n, p)) in first.iter().enumerate() {
        let k = second[i].len() as f64; let y = (r + k / 2.0) * 40.0 + 8.0; b += &(ln(12.0, h / 2.0, 110.0, y, "") + &txt(58.0, (h / 2.0 + y) / 2.0 - 7.0 * sgn(h / 2.0 - y + 0.01), p, MID) + &txt(118.0, y + 5.0, n, IT));
        for (j, (m, q)) in second[i].iter().enumerate() { let z = (r + j as f64 + 0.5) * 40.0 + 8.0; b += &(ln(142.0, y, 240.0, z, "") + &txt(190.0, (y + z) / 2.0 - if z > y { -15.0 } else { 6.0 }, q, MID) + &txt(248.0, z + 5.0, m, IT)); }
        r += k;
    }
    wrap(285.0, h, b, "Tree diagram")
}
/// Force diagram: a body with labelled arrows at given angles (degrees anticlockwise from east).
pub fn forces(arrows: &[(f64, String)]) -> String {
    let (cx, cy) = (150.0, 105.0); let mut b = rect(cx - 20.0, cy - 15.0, 40.0, 30.0);
    for (a, l) in arrows { let r = a.to_radians(); let (c, s) = (r.cos(), -r.sin()); let st = if c.abs() * 15.0 > s.abs() * 20.0 { 20.0 / c.abs() } else { 15.0 / s.abs() }; let (x, y) = (cx + c * 75.0, cy + s * 75.0); b += &(ln(cx + c * st, cy + s * st, x, y, "") + &format!("<g transform=\"translate({:.1} {:.1}) rotate({:.1})\"><path d=\"M0 0l-9 -4v8Z\" class=\"dot\"/></g>", cx + c * 79.0, cy + s * 79.0, -a) + &txt(x + c * 12.0, y + s * 14.0 + 5.0, l, if c > 0.3 { "text-anchor=\"start\"" } else if c < -0.3 { "text-anchor=\"end\"" } else { MID })); }
    wrap(300.0, 210.0, b, "Forces on a body")
}
/// Straight-line graph against time with its corner values marked on both axes.
pub fn lines(pts: &[[f64; 2]], yl: &str, xl: &str) -> String {
    let (tm, vm) = (pts[pts.len() - 1][0], pts.iter().map(|p| p[1]).fold(0.0, f64::max)); let x = |t: f64| 55.0 + t / tm * 290.0; let y = |v: f64| 160.0 - v / vm * 115.0;
    let mut b = ln(55.0, 160.0, 378.0, 160.0, "ax") + &ln(55.0, 160.0, 55.0, 18.0, "ax") + &txt(55.0, 13.0, yl, MID) + &txt(380.0, 178.0, xl, "text-anchor=\"end\"") + &txt(42.0, 174.0, "O", IT) + &ln(55.0, y(vm), x(pts[1][0]), y(vm), "dash") + &txt(48.0, y(vm) + 5.0, &crate::maths::nm(vm), "text-anchor=\"end\"");
    b += &path(&format!("M{}", pts.iter().map(|p| format!("{:.1} {:.1}", x(p[0]), y(p[1]))).collect::<Vec<_>>().join("L")), "cv");
    for p in &pts[1..] { b += &(ln(x(p[0]), 160.0, x(p[0]), y(p[1]), "dash") + &txt(x(p[0]) - if p[0] == tm { 8.0 } else { 0.0 }, 176.0, &crate::maths::nm(p[0]), MID)); }
    wrap(390.0, 186.0, b, "Graph against time")
}