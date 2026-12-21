//! Draws Asymptote Math, the app's own font, from the pen paths in glyphs.txt, and writes it as a TrueType
//! file with a MATH table so that browsers can stretch its brackets, roots, sums and integrals.
//! Use: font OUT.ttf. No libraries.
use std::collections::BTreeMap;

type V = (f64, f64);
const PEN: (f64, f64, f64) = (38.0, 24.0, 22.0); // half-widths of the nib and its angle
const SYM: (f64, f64, f64) = (27.0, 27.0, 0.0); // round, for symbols
const SLANT: f64 = 0.2;
const AXIS: f64 = 250.0;
const K: f64 = 0.57; // a little squarer than a true ellipse (0.5523)

#[derive(Clone, Debug)] enum Op { Run(Vec<[V; 4]>, bool), Dot(V, f64), Pen((f64, f64, f64)), Box(V, V) }
#[derive(Clone, Copy, Debug)] struct Pt { x: f64, y: f64, on: bool }
type Contour = Vec<Pt>;
fn add(a: V, b: V) -> V { (a.0 + b.0, a.1 + b.1) } fn sub(a: V, b: V) -> V { (a.0 - b.0, a.1 - b.1) } fn mul(a: V, k: f64) -> V { (a.0 * k, a.1 * k) } fn len(a: V) -> f64 { a.0.hypot(a.1) } fn unit(a: V) -> V { let l = len(a).max(1e-9); (a.0 / l, a.1 / l) } fn cross(a: V, b: V) -> f64 { a.0 * b.1 - a.1 * b.0 } fn dot(a: V, b: V) -> f64 { a.0 * b.0 + a.1 * b.1 }

fn read(path: &str) -> Vec<Op> {
    let t: Vec<&str> = path.split_whitespace().collect(); let mut i = 0; let mut o = vec![]; let mut run: Vec<[V; 4]> = vec![]; let mut at: Option<V> = None;
    let line = |a: V, b: V| [a, add(a, mul(sub(b, a), 1.0 / 3.0)), add(a, mul(sub(b, a), 2.0 / 3.0)), b];
    macro_rules! end { () => { if !run.is_empty() { o.push(Op::Run(std::mem::take(&mut run), false)); } } }
    while i < t.len() {
        let c = t[i]; i += 1; let mut n = || { let v: f64 = t[i].parse().unwrap_or_else(|_| panic!("number expected in {path}")); i += 1; v };
        match c {
            "M" => { let p = (n(), n()); end!(); at = Some(p); } "L" => { let p = (n(), n()); run.push(line(at.unwrap(), p)); at = Some(p); }
            "C" => { let s = [(n(), n()), (n(), n()), (n(), n())]; run.push([at.unwrap(), s[0], s[1], s[2]]); at = Some(s[2]); }
            "D" => { let d = Op::Dot((n(), n()), n()); end!(); o.push(d); } "W" => { let w = Op::Pen((n(), n(), n())); end!(); o.push(w); } "B" => { let b = Op::Box((n(), n()), (n(), n())); end!(); o.push(b); }
            "E" => {
                let (cx, cy, rx, ry, a, b) = (n(), n(), n(), n(), n(), n()); let full = (b - a).abs() >= 359.9; let k = ((b - a).abs() / 90.0).ceil().max(1.0) as usize; let st = (b - a) / k as f64; let h = K * (st.to_radians() / 4.0).tan() / (22.5f64).to_radians().tan();
                let p = |d: f64| { let r = d.to_radians(); (cx + rx * r.cos(), cy + ry * r.sin()) }; let g = |d: f64| { let r = d.to_radians(); (-rx * r.sin(), ry * r.cos()) };
                let first = p(a); if full { end!(); } else if at.map_or(true, |q| len(sub(q, first)) > 12.0) { end!(); }
                let mut segs: Vec<[V; 4]> = (0..k).map(|j| { let (u, v) = (a + st * j as f64, a + st * (j + 1) as f64); [p(u), add(p(u), mul(g(u), h)), sub(p(v), mul(g(v), h)), p(v)] }).collect(); if !run.is_empty() { segs[0][0] = at.unwrap(); }
                if full { o.push(Op::Run(segs, true)); at = None; } else { run.extend(segs); at = Some(p(b)); }
            }
            x => panic!("unknown step {x} in {path}"),
        }
    } end!(); o
}
/// How far the edge of the nib is from its middle in the direction n.
fn reach(n: V, w: (f64, f64, f64)) -> V { let r = w.2.to_radians(); let (c, s) = (r.cos(), r.sin()); let l = (n.0 * c + n.1 * s, -n.0 * s + n.1 * c); let d = ((w.0 * l.0).powi(2) + (w.1 * l.1).powi(2)).sqrt().max(1e-9); let q = (w.0 * w.0 * l.0 / d, w.1 * w.1 * l.1 / d); (q.0 * c - q.1 * s, q.0 * s + q.1 * c) }
/// Join edge points with curves: where the tangents at two neighbours cross is the point that bends the curve.
fn edge(p: &[(V, V)], o: &mut Contour) {
    for (i, (a, t)) in p.iter().enumerate() { o.push(Pt { x: a.0, y: a.1, on: true }); if let Some((b, u)) = p.get(i + 1) { let d = sub(*b, *a); let c = cross(*t, *u); if c.abs() > 0.02 && len(d) > 3.0 { let k = cross(d, *u) / c; let q = add(*a, mul(*t, k)); if k.abs() < len(d) * 1.5 && dot(sub(q, *a), d) > 0.0 && dot(sub(*b, q), d) > 0.0 { o.push(Pt { x: q.0, y: q.1, on: false }); } } } }
}
fn ease(s: &[V; 4], t: f64) -> (V, V) { let u = 1.0 - t; let p = add(add(mul(s[0], u * u * u), mul(s[1], 3.0 * u * u * t)), add(mul(s[2], 3.0 * u * t * t), mul(s[3], t * t * t))); let d = add(add(mul(sub(s[1], s[0]), u * u), mul(sub(s[2], s[1]), 2.0 * u * t)), mul(sub(s[3], s[2]), t * t)); (p, unit(d)) }
fn stroke(segs: &[[V; 4]], closed: bool, w: (f64, f64, f64), out: &mut Vec<Contour>) {
    // split at corners: each smooth piece is drawn by itself, and the round nib joins them
    let mut runs: Vec<Vec<[V; 4]>> = vec![]; for s in segs { let fresh = match runs.last().and_then(|r| r.last()) { Some(p) => dot(ease(p, 1.0).1, ease(s, 0.0).1) < 0.995, None => true }; if fresh { runs.push(vec![]); } runs.last_mut().unwrap().push(*s); }
    for r in runs {
        let mut mid: Vec<(V, V)> = vec![]; for (i, s) in r.iter().enumerate() { let straight = cross(unit(sub(s[1], s[0])), unit(sub(s[3], s[0]))).abs() < 1e-6 && cross(unit(sub(s[2], s[0])), unit(sub(s[3], s[0]))).abs() < 1e-6; let n = if straight { 1 } else { 5 }; for k in (if i == 0 { 0 } else { 1 })..=n { mid.push(ease(s, k as f64 / n as f64)); } }
        let side = |k: f64| mid.iter().map(|(p, t)| { let n = (-t.1 * k, t.0 * k); (add(*p, reach(n, w)), mul(*t, k)) }).collect::<Vec<_>>(); let (l, mut rt) = (side(1.0), side(-1.0)); rt.reverse();
        if closed && len(sub(mid[0].0, mid[mid.len() - 1].0)) < 1.0 { for e in [l, rt] { let mut c = vec![]; edge(&e, &mut c); c.pop(); out.push(c); } continue; }
        let cap = |p: V, t: V| (0..=6).map(|i| { let a = std::f64::consts::PI * i as f64 / 6.0; let n0 = (-t.1, t.0); let n = (n0.0 * a.cos() + t.0 * a.sin(), n0.1 * a.cos() + t.1 * a.sin()); (add(p, reach(n, w)), (n.1, -n.0)) }).collect::<Vec<_>>();
        let mut c = vec![]; edge(&l, &mut c); c.pop(); let (e, s) = (mid[mid.len() - 1], mid[0]); edge(&cap(e.0, e.1), &mut c); c.pop(); edge(&rt, &mut c); c.pop(); edge(&cap(s.0, mul(s.1, -1.0)), &mut c); c.pop(); out.push(c);
    }
}
fn outline(ops: &[Op], pen: (f64, f64, f64), f: &dyn Fn(V) -> V) -> Vec<Contour> {
    let mut w = pen; let mut o = vec![];
    for x in ops { match x { Op::Pen(p) => w = *p, Op::Run(s, c) => { let s: Vec<[V; 4]> = s.iter().map(|q| q.map(f)).collect(); stroke(&s, *c, w, &mut o); } Op::Dot(p, r) => { let p = f(*p); let e: Vec<(V, V)> = (0..=8).map(|i| { let a = -(i as f64) * std::f64::consts::FRAC_PI_4; (add(p, (r * a.cos(), r * a.sin())), (a.sin(), -a.cos())) }).collect(); let mut c = vec![]; edge(&e, &mut c); c.pop(); o.push(c); } Op::Box(a, b) => { let (a, b) = (f(*a), f(*b)); o.push([(a.0, a.1), (a.0, b.1), (b.0, b.1), (b.0, a.1)].iter().map(|p| Pt { x: p.0, y: p.1, on: true }).collect()); } } } o
}
fn bounds(c: &[Contour]) -> [f64; 4] { let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN]; for p in c.iter().flatten().filter(|p| p.on) { b[0] = b[0].min(p.x); b[1] = b[1].min(p.y); b[2] = b[2].max(p.x); b[3] = b[3].max(p.y); } if b[0] > b[2] { [0.0; 4] } else { b } }

struct Glyph { name: String, adv: f64, c: Vec<Contour>, it: f64 }
#[derive(Default)] struct Font { g: Vec<Glyph>, map: BTreeMap<u32, usize> }
impl Font {
    fn push(&mut self, name: &str, adv: f64, c: Vec<Contour>) -> usize { self.g.push(Glyph { name: name.into(), adv, c, it: 0.0 }); self.g.len() - 1 }
    /// Draw a path with its own pen, moved so that it starts `l` from the left.
    fn draw(&mut self, name: &str, path: &str, l: f64, r: f64, pen: (f64, f64, f64)) -> usize { let o = read(path); let b = bounds(&outline(&o, pen, &|p| p)); let d = l - b[0]; let c = outline(&o, pen, &|p| (p.0 + d, p.1)); self.push(name, b[2] - b[0] + l + r, c) }
    /// The same path made taller about the axis, keeping the weight of the pen. Wider by the square root of that.
    fn taller(&mut self, name: &str, path: &str, l: f64, r: f64, k: f64, wide: f64) -> usize { let o = read(path); let f = |p: V| (p.0 * wide, AXIS + (p.1 - AXIS) * k); let b = bounds(&outline(&o, SYM, &f)); let d = l - b[0]; let c = outline(&o, SYM, &|p| { let q = f(p); (q.0 + d, q.1) }); self.push(name, b[2] - b[0] + l + r, c) }
    /// A piece of a tall bracket: x stays as drawn, and it starts at y = 0.
    fn piece(&mut self, name: &str, path: &str, dx: f64, adv: f64) -> (usize, u16) { let o = read(path); let b = bounds(&outline(&o, SYM, &|p| p)); let c = outline(&o, SYM, &|p| (p.0 + dx, p.1 - b[1])); let h = (b[3] - b[1]).round() as u16; (self.push(name, adv, c), h) }
    fn ink(&self, g: usize) -> [f64; 4] { bounds(&self.g[g].c) }
}
fn italic(c: char) -> Option<u32> { let u = c as u32; Some(match c { 'h' => 0x210E, 'a'..='z' => 0x1D44E + u - 97, 'A'..='Z' => 0x1D434 + u - 65, '\u{3b1}'..='\u{3c9}' => 0x1D6FC + u - 0x3b1, '\u{391}'..='\u{3a9}' => 0x1D6E2 + u - 0x391, '∂' => 0x1D715, _ => return None }) }

#[derive(Default)] struct B(Vec<u8>);
impl B { fn u8(&mut self, v: u8) { self.0.push(v); } fn u16(&mut self, v: u16) { self.0.extend(v.to_be_bytes()); } fn i16(&mut self, v: i16) { self.0.extend(v.to_be_bytes()); } fn u32(&mut self, v: u32) { self.0.extend(v.to_be_bytes()); } fn put(&mut self, b: &[u8]) { self.0.extend(b); } fn pad(&mut self, n: usize) { while self.0.len() % n != 0 { self.0.push(0); } } fn at16(&mut self, p: usize, v: usize) { assert!(v < 65536); self.0[p..p + 2].copy_from_slice(&(v as u16).to_be_bytes()); } fn n(&self) -> usize { self.0.len() } }
fn coverage(g: &[usize]) -> Vec<u8> { let mut b = B::default(); b.u16(1); b.u16(g.len() as u16); for x in g { b.u16(*x as u16); } b.0 }
type Part = (usize, u16, u16, u16, bool); // glyph, connector at the start, at the end, full length, may repeat
struct Grow { g: usize, var: Vec<(usize, u16)>, parts: Vec<Part> }
fn construction(v: &Grow) -> Vec<u8> { let mut b = B::default(); b.u16(0); b.u16(v.var.len() as u16); for (g, h) in &v.var { b.u16(*g as u16); b.u16(*h); } if !v.parts.is_empty() { let at = b.n(); b.at16(0, at); b.i16(0); b.u16(0); b.u16(v.parts.len() as u16); for p in &v.parts { for x in [p.0 as u16, p.1, p.2, p.3, p.4 as u16] { b.u16(x); } } } b.0 }

fn main() {
    let out = std::env::args().nth(1).expect("where to write the font"); let mut f = Font::default();
    f.draw(".notdef", "M 60 27 L 60 653 L 400 653 L 400 27 L 60 27", 50.0, 50.0, SYM); let sp = f.push("space", 250.0, vec![]); for c in [0x20, 0xa0] { f.map.insert(c, sp); }
    let mut part = ""; let mut pen = PEN;
    for l in include_str!("glyphs.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        if l.starts_with('[') && l.ends_with(']') { part = l; continue; } if let Some(w) = l.strip_prefix("W ").filter(|w| w.split(' ').count() == 3) { let v: Vec<f64> = w.split(' ').map(|x| x.parse().unwrap()).collect(); pen = (v[0], v[1], v[2]); continue; }
        let (ch, rest) = l.split_once(char::is_whitespace).unwrap(); let rest = rest.trim_start(); let first = ch.chars().next().unwrap(); let (a, rest) = rest.split_once(' ').unwrap(); let name = format!("uni{:04X}", first as u32);
        if let Some(w) = a.strip_prefix('w') { let c = outline(&read(rest), pen, &|p| p); let g = f.push(&name, w.parse().unwrap(), c); for c in ch.chars() { f.map.insert(c as u32, g); } continue; }
        let (b, path) = rest.split_once(' ').unwrap(); let (l, r): (f64, f64) = (a.parse().unwrap(), b.parse().unwrap());
        if part != "[italic]" { let g = f.draw(&name, path, l, r, pen); for c in ch.chars() { f.map.insert(c as u32, g); } }
        if part == "[italic]" || part == "[both]" {
            // side-bearings are those of the upright drawing; the slant turns about half the x-height, and the top may lean into the next space
            let o = read(path); let b = bounds(&outline(&o, pen, &|p| p)); let d = l - b[0]; let c = outline(&o, pen, &|p| (p.0 + d + (p.1 - 225.0) * SLANT, p.1)); let ink = bounds(&c); let lean = (ink[2] - (b[2] + d)).max(0.0); let low = (-ink[0] - 70.0).max(0.0); let c = c.into_iter().map(|c| c.into_iter().map(|p| Pt { x: p.x + low, ..p }).collect()).collect();
            let g = f.push(&format!("{name}.it"), b[2] - b[0] + l + r + lean * 0.62 + low, c); f.map.insert(italic(first).unwrap(), g); if !first.is_ascii() { f.map.entry(first as u32).or_insert(g); }
        }
    }
    // ---- symbols that grow
    let mut up: Vec<Grow> = vec![]; let mut across: Vec<Grow> = vec![]; let h = |f: &Font, g: usize| { let b = f.ink(g); (b[3] - b[1]).ceil() as u16 };
    let tall = |f: &mut Font, c: char, path: &str, l: f64, r: f64, sizes: &[f64]| { let g = f.draw(&format!("uni{:04X}", c as u32), path, l, r, SYM); f.map.insert(c as u32, g); let mut v = vec![(g, h(f, g))]; for (i, k) in sizes.iter().enumerate() { let n = f.taller(&format!("uni{:04X}.v{}", c as u32, i + 1), path, l, r, *k, 1.0 + (k - 1.0) * 0.28); v.push((n, h(f, n))); } Grow { g, var: v, parts: vec![] } };
    let flip = |p: &str, w: f64| { let t: Vec<&str> = p.split(' ').collect(); let mut o = vec![]; let mut i = 0; while i < t.len() { if t[i].parse::<f64>().is_err() { o.push(t[i].to_string()); i += 1; } else { o.push(format!("{}", w - t[i].parse::<f64>().unwrap())); o.push(t[i + 1].to_string()); i += 2; } } o.join(" ") };
    let sizes = [1.25, 1.6, 2.1, 2.7];
    let paren = "M 200 700 C 110 580 70 430 70 250 C 70 70 110 -80 200 -200"; let brack = "M 190 700 L 70 700 L 70 -200 L 190 -200"; let brace = "M 230 700 C 165 700 145 660 145 580 L 145 360 C 145 290 125 255 60 250 M 60 250 C 125 245 145 210 145 140 L 145 -80 C 145 -160 165 -200 230 -200";
    for (c, d, p, w) in [('(', ')', paren, 300.0), ('[', ']', brack, 300.0), ('{', '}', brace, 300.0)] {
        for (c, p, right) in [(c, p.to_string(), false), (d, flip(p, w), true)] {
            let (l, r) = if right { (30.0, 60.0) } else { (60.0, 30.0) }; let mut z = tall(&mut f, c, &p, l, r, &sizes); let q = |s: &str| if right { flip(s, 360.0) } else { s.to_string() }; let a = 400.0; let u = |s: &str| format!("uni{:04X}.{s}", c as u32);
            z.parts = match c { // from the bottom up
                '(' | ')' => { let (b, bh) = f.piece(&u("bot"), &q("M 300 0 C 150 190 90 380 90 600 L 90 760"), 0.0, a); let (e, eh) = f.piece(&u("ext"), &q("M 90 0 L 90 400"), 0.0, a); let (t, th) = f.piece(&u("top"), &q("M 300 760 C 150 570 90 380 90 160 L 90 0"), 0.0, a); vec![(b, 0, 150, bh, false), (e, 200, 200, eh, true), (t, 150, 0, th, false)] }
                '[' | ']' => { let (b, bh) = f.piece(&u("bot"), &q("M 250 0 L 90 0 L 90 500"), 0.0, a); let (e, eh) = f.piece(&u("ext"), &q("M 90 0 L 90 400"), 0.0, a); let (t, th) = f.piece(&u("top"), &q("M 250 500 L 90 500 L 90 0"), 0.0, a); vec![(b, 0, 200, bh, false), (e, 200, 200, eh, true), (t, 200, 0, th, false)] }
                _ => { let (b, bh) = f.piece(&u("bot"), &q("M 300 0 C 210 0 180 60 180 150 L 180 500"), 0.0, a); let (e, eh) = f.piece(&u("ext"), &q("M 180 0 L 180 400"), 0.0, a); let (m, mh) = f.piece(&u("mid"), &q("M 180 0 L 180 260 C 180 350 150 395 70 400 M 70 400 C 150 405 180 450 180 540 L 180 800"), 0.0, a); let (t, th) = f.piece(&u("top"), &q("M 300 500 C 210 500 180 440 180 350 L 180 0"), 0.0, a); vec![(b, 0, 200, bh, false), (e, 200, 200, eh, true), (m, 200, 200, mh, false), (e, 200, 200, eh, true), (t, 200, 0, th, false)] }
            }; up.push(z);
        }
    }
    let mut z = tall(&mut f, '|', "M 60 700 L 60 -200", 70.0, 70.0, &sizes); let (e, eh) = f.piece("bar.ext", "M 97 0 L 97 400", 0.0, 194.0); z.parts = vec![(e, 200, 200, eh, true), (e, 200, 200, eh, false)]; up.push(z);
    // the root ends exactly where the browser starts the line over it
    let root = |f: &mut Font, name: &str, t: f64, b: f64, w: f64| { let x = 40.0; let p = format!("M {} {} L {} {} L {} {} L {} {}", x, b + (t - b) * 0.42, x + 85.0, b + (t - b) * 0.42 + 45.0, x + 85.0 + w * 0.4, b + 40.0, x + 85.0 + w, t - 27.0); let o = read(&p); let c = outline(&o, SYM, &|p| p); let g = f.push(name, x + 85.0 + w, c); (g, h(f, g)) };
    let r0 = root(&mut f, "uni221A", 780.0, -180.0, 300.0); f.map.insert(0x221A, r0.0); let mut v = vec![r0]; for (i, s) in [1300.0, 1700.0, 2200.0, 2800.0, 3500.0].iter().enumerate() { v.push(root(&mut f, &format!("uni221A.v{}", i + 1), 250.0 + s / 2.0, 250.0 - s / 2.0, 330.0 + 40.0 * i as f64)); }
    let (b, bh) = f.piece("uni221A.bot", "M 40 640 L 130 690 L 320 13 L 500 1150 L 500 1700", 0.0, 500.0); let (e, eh) = f.piece("uni221A.ext", "M 500 0 L 500 500", 0.0, 500.0); let (t, th) = f.piece("uni221A.top", "M 500 0 L 500 600", 0.0, 500.0); up.push(Grow { g: r0.0, var: v, parts: vec![(b, 0, 300, bh, false), (e, 250, 250, eh, true), (t, 300, 0, th, false)] });
    for (c, p, big) in [('∑', "M 560 540 L 548 640 L 50 640 L 325 250 L 40 -140 L 560 -140 L 575 -35", &[1.5][..]), ('∏', "M 40 640 L 620 640 M 130 640 L 130 -140 M 530 640 L 530 -140", &[1.5]), ('∫', "M 400 690 C 385 765 300 775 262 690 C 235 630 225 500 215 250 C 205 0 195 -130 168 -190 C 130 -275 45 -265 30 -190", &[1.45, 2.0])] { let mut z = tall(&mut f, c, p, 40.0, 40.0, big); if c == '∫' { for (k, g) in z.var.clone().iter().enumerate() { f.g[g.0].it = [120.0, 170.0, 210.0][k]; } } z.parts = vec![]; up.push(z); }
    { let g = f.push("uni203E", 400.0, vec![[(0.0, 560.0), (0.0, 610.0), (400.0, 610.0), (400.0, 560.0)].iter().map(|p| Pt { x: p.0, y: p.1, on: true }).collect()]); f.map.insert(0x203E, g); across.push(Grow { g, var: vec![(g, 400)], parts: vec![(g, 150, 150, 400, true), (g, 150, 150, 400, false)] }); }
    { let g = f.map[&0x2192]; let w = { let b = f.ink(g); (b[2] - b[0]).ceil() as u16 }; let line = f.push("arrow.ext", 400.0, vec![[(0.0, 223.0), (0.0, 277.0), (400.0, 277.0), (400.0, 223.0)].iter().map(|p| Pt { x: p.0, y: p.1, on: true }).collect()]); let head = f.push("arrow.head", 450.0, outline(&read("M 0 250 L 423 250 M 253 410 C 293 320 353 270 423 250 M 423 250 C 353 230 293 180 253 90"), SYM, &|p| p)); across.push(Grow { g, var: vec![(g, w)], parts: vec![(line, 150, 150, 400, true), (head, 150, 0, 450, false)] }); }

    // ---- tables
    let n = f.g.len(); let (mut glyf, mut loca, mut hmtx) = (B::default(), B::default(), B::default()); let (mut all, mut maxp, mut maxc) = ([i16::MAX, i16::MAX, i16::MIN, i16::MIN], 0, 0); let (mut wide, mut sum) = (0u16, 0u32);
    for g in &f.g {
        loca.u32(glyf.n() as u32); let adv = g.adv.round() as u16; wide = wide.max(adv); sum += adv as u32;
        let cs: Vec<Vec<(i16, i16, bool)>> = g.c.iter().map(|c| { let mut v: Vec<(i16, i16, bool)> = c.iter().map(|p| (p.x.round() as i16, p.y.round() as i16, p.on)).collect(); v.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1 && a.2 == b.2); if v.len() > 1 && v[0].0 == v[v.len() - 1].0 && v[0].1 == v[v.len() - 1].1 { v.pop(); } v }).filter(|c| c.len() > 2).collect();
        if cs.is_empty() { hmtx.u16(adv); hmtx.i16(0); continue; } let pts: Vec<(i16, i16, bool)> = cs.concat(); let bb = [pts.iter().map(|p| p.0).min().unwrap(), pts.iter().map(|p| p.1).min().unwrap(), pts.iter().map(|p| p.0).max().unwrap(), pts.iter().map(|p| p.1).max().unwrap()];
        for i in 0..2 { all[i] = all[i].min(bb[i]); all[i + 2] = all[i + 2].max(bb[i + 2]); } maxp = maxp.max(pts.len()); maxc = maxc.max(cs.len()); hmtx.u16(adv); hmtx.i16(bb[0]);
        glyf.i16(cs.len() as i16); for v in bb { glyf.i16(v); } let mut e = 0; for c in &cs { e += c.len(); glyf.u16(e as u16 - 1); } glyf.u16(0);
        let (mut fl, mut xs, mut ys) = (vec![], B::default(), B::default()); let (mut px, mut py) = (0i16, 0i16); for (i, p) in pts.iter().enumerate() { let mut k = p.2 as u8 | if i == 0 { 0x40 } else { 0 }; for (d, o, s, r) in [(p.0 - px, &mut xs, 2u8, 16u8), (p.1 - py, &mut ys, 4, 32)] { if d == 0 { k |= r; } else if d.abs() < 256 { k |= s | if d > 0 { r } else { 0 }; o.u8(d.unsigned_abs() as u8); } else { o.i16(d); } } px = p.0; py = p.1; fl.push(k); } glyf.put(&fl); glyf.put(&xs.0); glyf.put(&ys.0); glyf.pad(4);
    } loca.u32(glyf.n() as u32);
    let mut cmap = B::default(); let low: Vec<(u32, usize)> = f.map.iter().filter(|m| *m.0 < 0xffff).map(|m| (*m.0, *m.1)).collect(); for v in [0, 2, 3, 1] { cmap.u16(v); } cmap.u32(20); cmap.u16(3); cmap.u16(10); let s4 = 16 + 8 * (low.len() + 1); cmap.u32(20 + s4 as u32); let k = low.len() as u16 + 1; let pw = 1u16 << (15 - k.leading_zeros()); for v in [4, s4 as u16, 0, k * 2, pw * 2, pw.trailing_zeros() as u16, k * 2 - pw * 2] { cmap.u16(v); } for m in &low { cmap.u16(m.0 as u16); } cmap.u16(0xffff); cmap.u16(0); for m in &low { cmap.u16(m.0 as u16); } cmap.u16(0xffff); for m in &low { cmap.u16((m.1 as u16).wrapping_sub(m.0 as u16)); } cmap.u16(1); for _ in 0..k { cmap.u16(0); }
    cmap.u16(12); cmap.u16(0); cmap.u32(16 + 12 * f.map.len() as u32); cmap.u32(0); cmap.u32(f.map.len() as u32); for (c, g) in &f.map { cmap.u32(*c); cmap.u32(*c); cmap.u32(*g as u32); }
    let mut head = B::default(); for v in [0x00010000u32, 0x00010300, 0, 0x5F0F3CF5] { head.u32(v); } head.u16(0x000B); head.u16(1000); for _ in 0..2 { head.u32(0); head.u32(0xE5A0_0000); } for v in all { head.i16(v); } for v in [0u16, 8, 2, 1, 0] { head.u16(v); }
    let mut hhea = B::default(); hhea.u32(0x00010000); hhea.i16(900); hhea.i16(-280); hhea.i16(0); hhea.u16(wide); hhea.i16(all[0]); hhea.i16(0); hhea.i16(all[2]); hhea.i16(1); for _ in 0..7 { hhea.i16(0); } hhea.u16(n as u16);
    let mut maxpt = B::default(); maxpt.u32(0x00010000); for v in [n as u16, maxp as u16, maxc as u16, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0] { maxpt.u16(v); }
    let mut os2 = B::default(); os2.u16(4); os2.i16((sum / n as u32) as i16); for v in [400u16, 5, 0] { os2.u16(v); } for v in [650i16, 600, 0, 75, 650, 600, 0, 350, 50, 260, 0] { os2.i16(v); } os2.put(&[2, 0, 5, 3, 0, 0, 0, 0, 0, 0]); for v in [0x80000003u32, 0x02000000, 0, 0] { os2.u32(v); } os2.put(b"ASYM"); os2.u16(0x40); os2.u16(0x20); os2.u16(0xffff); for v in [900i16, -280, 60] { os2.i16(v); } os2.u16(900.max(all[3]) as u16); os2.u16((-all[1]).max(280) as u16); os2.u32(1); os2.u32(0); os2.i16(455); os2.i16(680); os2.u16(0); os2.u16(32); os2.u16(1);
    let names = ["", "Asymptote Math", "Regular", "Asymptote Math 1.3", "Asymptote Math", "Version 1.3", "AsymptoteMath-Regular"]; let mut name = B::default(); name.u16(0); name.u16(6); name.u16(6 + 72); let mut text = B::default(); for (i, s) in names.iter().enumerate().skip(1) { let at = text.n(); for c in s.encode_utf16() { text.u16(c); } for v in [3, 1, 0x409, i as u16, (text.n() - at) as u16, at as u16] { name.u16(v); } } name.put(&text.0);
    let mut post = B::default(); post.u32(0x00030000); post.u32(0); post.i16(-100); post.i16(50); for _ in 0..5 { post.u32(0); } let mut gasp = B::default(); for v in [1u16, 1, 0xffff, 15] { gasp.u16(v); }
    // MATH: constants in the order of the OpenType specification
    let mut c = B::default(); c.i16(72); c.i16(56); c.u16(1300); c.u16(1250);
    let vals = [150i16, 250, 455, 680, 170, 380, 120, 380, 310, 130, 250, 180, 370, 40, 110, 160, 110, 600, 450, 690, 350, 690, 160, 350, 110, 600, 100, 100, 400, 690, 360, 690, 70, 130, 50, 70, 130, 350, 90, 150, 50, 50, 150, 50, 50, 70, 120, 54, 54, 60, -400]; assert_eq!(vals.len(), 51); for v in vals { c.i16(v); c.u16(0); } c.i16(62);
    let mut info = B::default(); for v in [8u16, 0, 0, 0] { info.u16(v); } let its: Vec<usize> = (0..n).filter(|g| f.g[*g].it > 0.0).collect(); info.u16(4 + 4 * its.len() as u16); info.u16(its.len() as u16); for g in &its { info.i16(f.g[*g].it as i16); info.u16(0); } info.put(&coverage(&its));
    for s in [&mut up, &mut across] { s.sort_by_key(|z| z.g); } let mut var = B::default(); var.u16(60); var.u16(0); var.u16(0); var.u16(up.len() as u16); var.u16(across.len() as u16); let slots = var.n(); for _ in 0..up.len() + across.len() { var.u16(0); } for (i, s) in [&up, &across].iter().enumerate() { let at = var.n(); var.at16(2 + 2 * i, at); var.put(&coverage(&s.iter().map(|z| z.g).collect::<Vec<_>>())); } for (i, z) in up.iter().chain(&across).enumerate() { let at = var.n(); var.at16(slots + 2 * i, at); var.put(&construction(z)); }
    let mut math = B::default(); math.u32(0x00010000); math.u16(10); math.u16(10 + c.n() as u16); math.u16((10 + c.n() + info.n()) as u16); math.put(&c.0); math.put(&info.0); math.put(&var.0);
    let mut t: Vec<(&[u8; 4], Vec<u8>)> = vec![(b"MATH", math.0), (b"OS/2", os2.0), (b"cmap", cmap.0), (b"gasp", gasp.0), (b"glyf", glyf.0), (b"head", head.0), (b"hhea", hhea.0), (b"hmtx", hmtx.0), (b"loca", loca.0), (b"maxp", maxpt.0), (b"name", name.0), (b"post", post.0)]; t.sort_by_key(|x| *x.0);
    let check = |b: &[u8]| b.chunks(4).fold(0u32, |s, c| { let mut w = [0; 4]; w[..c.len()].copy_from_slice(c); s.wrapping_add(u32::from_be_bytes(w)) }); let mut o = B::default(); o.u32(0x00010000); let k = t.len() as u16; let p = 1u16 << (15 - k.leading_zeros()); for v in [k, p * 16, p.trailing_zeros() as u16, k * 16 - p * 16] { o.u16(v); } let mut at = 12 + 16 * t.len(); for (tag, b) in &t { o.put(*tag); o.u32(check(b)); o.u32(at as u32); o.u32(b.len() as u32); at += (b.len() + 3) & !3; } let mut hp = 0; for (tag, b) in &t { if *tag == b"head" { hp = o.n(); } o.put(b); o.pad(4); } let s = 0xB1B0AFBAu32.wrapping_sub(check(&o.0)); o.0[hp + 8..hp + 12].copy_from_slice(&s.to_be_bytes());
    std::fs::write(&out, &o.0).unwrap(); println!("{} glyphs, {} characters, {} KB ({})", n, f.map.len(), o.n() / 1024, f.g[1].name);
}
