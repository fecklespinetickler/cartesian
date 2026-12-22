//! Death mode for Further Maths: the longest, least guided questions the papers could fairly ask.
use super::*;
const TRI: [(f64, f64, f64); 5] = [(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (8.0, 15.0, 17.0), (7.0, 24.0, 25.0)];
fn tm(c: f64, first: bool) -> String { if first { co(c) } else { sc(c) } }
/// k e^{at}, as TeX and as something to type.
fn ex(c: f64, a: f64, first: bool) -> String { if a == 0.0 { return if first { js(c) } else { sg(c) }; } format!("{}e^{{{}t}}", tm(c, first), co(a)) }
fn cube(e: [f64; 3]) -> [f64; 5] { let [a, b, c] = e; let p1 = a; let p2 = a * a - 2.0 * b; let p3 = a * p2 - b * a + 3.0 * c; let p4 = a * p3 - b * p2 + c * p1; [p1, p2, p3, p4, a * p4 - b * p3 + c * p2] }

fn rootsum(r: &mut Rng) -> Q {
    let e = [r.nz(-4.0, 4.0), r.nz(-5.0, 5.0), r.nz(-5.0, 5.0)]; let p = cube(e); let w = [-p[1], e[1] * e[1] - 2.0 * e[2] * e[0], -e[2] * e[2]];
    qs(t!(r"The equation $${poly(&[1.0, -e[0], e[1], -e[2]])}=0$ has roots $\alpha$, $\beta$ and $\gamma$. Do not try to find them."), vec![
        p_(r"Find $\alpha^2+\beta^2+\gamma^2$ and $\alpha^3+\beta^3+\gamma^3$. Enter them as a pair.", pt(vals![p[1], p[2]]), ms![t!(r"B1 $\sum\alpha=${e[0]}$, $\sum\alpha\beta=${e[1]}$ and $\alpha\beta\gamma=${e[2]}$"), t!(r"A1 $\sum\alpha^2=(${e[0]})^2-2(${e[1]})=${p[1]}$"), "M1 Puts each root into the equation and adds the three results", t!(r"A1 $\sum\alpha^3=${p[2]}$")]),
        p_(r"Find $\alpha^4+\beta^4+\gamma^4$.", num(p[3]), ms!["M1 Multiplies the equation by $x$, puts in each root and adds", t!(r"A1 $\sum\alpha^4=${p[3]}$")]),
        p_(r"The equation $w^3+aw^2+bw+c=0$ has roots $\alpha^2$, $\beta^2$ and $\gamma^2$. Find $a$, $b$ and $c$, and enter $(a,b,c)$.", pt(vals![w[0], w[1], w[2]]), ms![r"M1 Puts $x=\sqrt{w}$, gathers the odd powers on one side and squares, or uses the new sums and products", t!(r"M1 $\sum\alpha^2\beta^2=\left(\sum\alpha\beta\right)^2-2\alpha\beta\gamma\sum\alpha=${w[1]}$"), t!(r"A1 $a=${w[0]}$, $b=${w[1]}$, $c=${w[2]}$")]),
    ], { let c = cube([-w[0], w[1], -w[2]]); eq(c[1], p[3]) && eq(p[1] * p[1] - 2.0 * w[1], p[3]) })
}
fn matpow(r: &mut Rng) -> Q {
    let (a, b) = (r.int(2.0, 5.0), r.nz(1.0, 9.0)); let big = r.pick(&[1e4, 1e5, 1e6, 1e8]); let f = |n: f64| b * (pw(a, n) - 1.0) / (a - 1.0); let n = (1..60).map(|n| n as f64).find(|n| f(*n) > big).unwrap(); let k = fr(b, a - 1.0); let k = if k == "1" { String::new() } else { k }; let mut m = (a, b); for _ in 1..5 { m = (m.0 * a, m.0 * b + m.1); }
    qs(t!(r"$\mathbf{M}=\begin{pmatrix}${a}&${b}\\0&1\end{pmatrix}$, and $\mathbf{M}^n=\begin{pmatrix}p&q\\0&1\end{pmatrix}$ for each positive integer $n$."), vec![
        p_("Find $q$ in terms of $n$.", expr(format!("{b}*({a}^n-1)/({a}-1)")).vars(&["n"]).lo(1.0).hi(5.0).pre("q=").show(t!(r"${k}(${a}^n-1)")), ms!["M1 Works out $\\mathbf{M}^2$ and $\\mathbf{M}^3$ and looks for the pattern", t!(r"M1 $q=${b}(1+${a}+${a}^2+\cdots+${a}^{n-1})$"), "M1 Sums the geometric series", t!(r"A1 $q=${k}(${a}^n-1)$")]),
        p_("Which statement completes the proof by induction?", mcq(r, t!(r"$${k}(${a}^k-1)+${b}\times${a}^k=${k}(${a}^{k+1}-1)$"), vec![t!(r"$${k}(${a}^k-1)+${b}=${k}(${a}^{k+1}-1)$"), t!(r"$${k}(${a}^k-1)\times${a}=${k}(${a}^{k+1}-1)$"), t!(r"$${k}(${a}^k-1)+${a}^k=${k}(${a}^{k+1}-1)$")]), ms![t!(r"B1 The top right entry of $\mathbf{M}^k\mathbf{M}$ is $${a}^k\times${b}+q_k\times1$")]),
        p_(t!(r"Find the least $n$ for which $q>${big}$."), num(n), ms![t!(r"M1 $${a}^n>${fr(big * (a - 1.0) + b, b)}$, and takes logs"), t!(r"A1 $n=${n}$")]),
    ], eq(m.1, f(5.0)))
}
fn invline(r: &mut Rng) -> Q {
    let (m, n) = r.until(|r| (r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)), |(m, n)| m != n && 1.0 - m + n != 0.0 && 1.0 - m + n != 1.0); let a = 1.0 - m; let (c, d) = (-m * n, a + m + n); let det = a * d - c; let ar = r.int(2.0, 12.0);
    qs(t!(r"$\mathbf{A}=\begin{pmatrix}${a}&1\\${c}&${d}\end{pmatrix}$ represents a linear transformation of the plane."), vec![
        p_("Two lines through the origin are mapped to themselves. Find their gradients.", set(vals![m, n]).pre("m="), ms![t!(r"M1 $(x,mx)$ goes to $\left((${a}+m)x,\;(${c}${sg(d)}m)x\right)$").replace("+-", "-"), t!(r"M1 This is still on $y=mx$ when $${c}${sc(d)}m=m(${a}+m)$"), t!(r#"A1 $${poly_in(&[1.0, a - d, -c], "m")}=0$"#), t!(r"A1 $m=${m}$ or $m=${n}$")]),
        p_("On one of these lines every single point stays where it is. Find its gradient.", num(m).pre("m="), ms![t!(r"M1 The $x$-coordinate must not change, so $${a}+m=1$"), t!(r"A1 $m=${m}$")]),
        p_(t!(r"A triangle of area $${ar}$ is transformed by $\mathbf{A}$ three times in succession. Find the area of the final image."), num(ar * det.abs().powi(3)), ms![t!(r"M1 $\det\mathbf{A}=${det}$, and areas are multiplied by its size each time"), t!(r"A1 $${ar}\times${det.abs()}^3=${ar * det.abs().powi(3)}$")]),
    ], eq(c + d * m, m * (a + m)) && eq(c + d * n, n * (a + n)) && eq(det, a + n))
}
fn sheaf(r: &mut Rng) -> Q {
    let (u, v) = r.until(|r| ([r.int(1.0, 3.0), r.nz(-3.0, 4.0), r.nz(-3.0, 4.0)], [r.int(1.0, 4.0), r.nz(-4.0, 4.0), r.nz(-4.0, 4.0)]), |(u, v)| u[0] * v[1] - u[1] * v[0] != 0.0); let (l, m) = (r.int(1.0, 3.0), r.pick(&[-2.0, -1.0, 1.0, 2.0])); let (x, y) = (r.nz(-4.0, 5.0), r.nz(-4.0, 5.0)); let (d, e) = (u[0] * x + u[1] * y, v[0] * x + v[1] * y); let w = [l * u[0] + m * v[0], l * u[1] + m * v[1], l * u[2] + m * v[2]]; let f = l * d + m * e; if w[0] == 0.0 || w[1] == 0.0 { return Q::retry(); }
    let lin = |a: f64, b: f64| format!("{}x{}y", co(a), sc(b));
    qs(t!(r"Three planes have equations $${lin(u[0], u[1])}${sc(u[2])}z=${d}$, $${lin(v[0], v[1])}${sc(v[2])}z=${e}$ and $${lin(w[0], w[1])}+pz=q$, where $p$ and $q$ are constants."), vec![
        p_("The planes do not meet at a single point. Find $p$.", num(w[2]).pre("p="), ms!["M1 The determinant of the matrix of coefficients must be 0", "M1 Expands it, giving a linear equation in $p$", t!(r"A1 $p=${w[2]}$")]),
        p_("In fact all three planes contain the same line. Find $q$.", num(f).pre("q="), ms!["M1 Looks for $\\lambda$ and $\\mu$ that make the third left-hand side from the first two", t!(r"A1 $\lambda=${l}$ and $\mu=${m}$"), t!(r"A1 $q=${l}(${d})${sg(m)}(${e})=${f}$").replace("1(", "(")]),
        p_("Find the point on that line where $z=0$. Enter $(x,y)$.", pt(vals![x, y]), ms![t!(r"M1 Solves $${lin(u[0], u[1])}=${d}$ and $${lin(v[0], v[1])}=${e}$"), t!(r"A1 $(${x},${y},0)$")]),
    ], eq(w[0] * x + w[1] * y, f) && eq(u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0]) + u[2] * (v[0] * w[1] - v[1] * w[0]), 0.0))
}
fn cosn(r: &mut Rng) -> Q {
    let n = r.pick(&[4.0, 5.0, 6.0, 7.0]); let k = r.int(1.0, 4.0); let c = r.int(1.0, 5.0); let half = pw(2.0, n - 1.0); let even = n % 2.0 == 0.0; let cs: Vec<f64> = (0..=((n - 1.0) / 2.0) as i32).map(|j| nCr(n, j as f64)).collect(); let mid = if even { nCr(n, n / 2.0) / 2.0 } else { 0.0 }; let term = |a: f64, m: f64| format!("{}\\cos{}\\theta", if a == 1.0 { String::new() } else { js(a) }, if m == 1.0 { String::new() } else { js(m) });
    let mut show = cs.iter().enumerate().map(|(j, a)| term(*a, n - 2.0 * j as f64)).collect::<Vec<_>>().join("+"); if even { show += &format!("+{}", js(mid)); } let mut co_: Vec<Val> = cs.iter().skip(1).map(|x| Val::N(*x)).collect(); if even { co_.push(Val::N(mid)); } let names = ["a", "b", "c", "d"]; let mut ask = format!("\\cos{}\\theta", js(n)); for j in 1..cs.len() { ask += &format!("+{}\\cos{}\\theta", names[j - 1], if n - 2.0 * j as f64 == 1.0 { String::new() } else { js(n - 2.0 * j as f64) }); } if even { ask += &format!("+{}", names[cs.len() - 1]); } let list = names[..co_.len()].join(",");
    let v = integrate(|x| c * (k * x).cos().powf(n), 0.0, PI / (2.0 * k)); let (typed, sh) = if even { (format!("{}*pi/{}", c * mid, half * 2.0 * k), pit(c * mid, half * 2.0 * k)) } else { let t: f64 = (1..=((n - 1.0) / 2.0) as i32).map(|i| 2.0 * i as f64).product(); let b: f64 = (1..=((n - 1.0) / 2.0) as i32).map(|i| 2.0 * i as f64 + 1.0).product(); (frs(c * t, b * k), fr(c * t, b * k)) }; let top = if k == 1.0 { r"\frac{\pi}{2}".to_string() } else { format!("\\frac{{\\pi}}{{{}}}", js(2.0 * k)) };
    qs("", vec![
        p_(t!(r"Use de Moivre's theorem to write $${half}\cos^{${n}}\theta=${ask}$. Enter $(${list})$."), pt(co_), ms![t!(r"M1 $(2\cos\theta)^{${n}}=\left(z+\frac{1}{z}\right)^{${n}}$ with $z=e^{\mathrm{i}\theta}$"), "M1 Expands and pairs the first term with the last, and so on", r"M1 $z^m+\frac{1}{z^m}=2\cos m\theta$", t!(r"A1 $${show}$")]),
        p_(t!(r"Hence find the exact value of $\int_0^{${top}}${co(c)}\cos^{${n}}${co(k)}x\,dx$."), num(typed.clone()).show(&sh), ms![t!(r"M1 Uses the result with $\theta=${co(k)}x$ and integrates each term"), "M1 Puts in the limits. Look at which of the sines are 0", t!(r"A1 $${sh}$")]),
    ], eq(val(&typed), v))
}
fn disc(r: &mut Rng) -> Q {
    let (a, b, h) = r.pick(&TRI); let k = r.pick(&[1.0, 2.0]); let (a, b, h) = (a * k, b * k, h * k); let q = r.int(1.0, (b.min(a) - 1.0).min(h - 1.0)); let th = (b / a).atan(); let al = (q / h).asin(); let t = (th + al, th - al);
    qs(t!(r"The complex number $z$ satisfies $|z-${a}-${b}\mathrm{i}|\leq${q}$."), vec![
        p_("Find the greatest and least possible values of $|z|$. Enter (greatest, least).", pt(vals![h + q, h - q]), ms![t!(r"M1 The points fill a circle with centre $(${a},${b})$ and radius $${q}$. The line from $O$ through the centre gives both answers"), t!(r"A1 $${h}+${q}=${h + q}$ and $${h}-${q}=${h - q}$")]),
        p_(r"Find the greatest possible value of $\arg z$, in radians to 3 significant figures.", num(t.0).sf(3.0), ms![t!(r"B1 The centre has argument $\arctan${fr(b, a)}=${sf(th, 3.0)}$"), t!(r"M1 The line from $O$ is a tangent, so the extra angle is $\arcsin\frac{${q}}{${h}}$"), t!(r"A1 $${sf(t.0, 3.0)}$")]),
        p_(t!(r"Find the greatest possible value of $|z+${a}${sg(-b)}\mathrm{i}|$."), num(hyp(&[2.0 * a, 0.0]) + q), ms![t!(r"M1 This is the distance from $(-${a},${b})$, which is $${2.0 * a}$ from the centre"), t!(r"A1 $${2.0 * a}+${q}=${2.0 * a + q}$")]),
    ], t.0 < PI && eq((0..3600).map(|i| { let u = i as f64 * PI / 1800.0; (b + q * u.sin()).atan2(a + q * u.cos()) }).fold(-9.0, f64::max), t.0))
}
fn apollo(r: &mut Rng) -> Q {
    let (p, m) = (r.int(-4.0, 5.0), r.int(1.0, 4.0)); let (q, c, s) = (p + 3.0 * m, p + 4.0 * m, 2.0 * m); if c <= s || p == 0.0 { return Q::retry(); } let al = (s / c).asin();
    qs(t!(r"The complex number $z$ satisfies $|z${sg(-p)}|=2|z${sg(-q)}|$."), vec![
        p_("The points that represent $z$ form a circle with centre $(c,0)$ and radius $\\rho$. Find $c$ and $\\rho$, and enter $(c,\\rho)$.", pt(vals![c, s]), ms![t!(r"M1 $(x${sg(-p)})^2+y^2=4(x${sg(-q)})^2+4y^2$"), t!(r"M1 $x^2+y^2${sc(-2.0 * c)}x+${c * c - s * s}=0$").replace("+-", "-"), t!(r"A1 Centre $(${c},0)$"), t!(r"A1 Radius $${s}$")]),
        p_("Find the greatest possible value of $|z|$.", num(c + s), ms![t!(r"B1 $${c}+${s}=${c + s}$")]),
        p_(r"Find the greatest possible value of $\arg z$, in radians to 3 significant figures.", num(al).sf(3.0), ms!["M1 The line from $O$ to the point is a tangent to the circle", t!(r"A1 $\arcsin${fr(s, c)}=${sf(al, 3.0)}$")]),
        p_("Find the exact modulus of $z$ when its argument is greatest.", num(format!("sqrt({})", c * c - s * s)).show(surdTex(c * c - s * s)), ms![t!(r"M1 The length of a tangent: $\sqrt{${c}^2-${s}^2}$"), t!(r"A1 $${surdTex(c * c - s * s)}$")]),
    ], (0..12).all(|i| { let u = i as f64 * 0.5; let (x, y) = (c + s * u.cos(), s * u.sin()); eq(hyp(&[x - p, y]), 2.0 * hyp(&[x - q, y])) }))
}
fn horn(r: &mut Rng) -> Q {
    let (k, c) = (r.int(1.0, 5.0), r.int(1.0, 6.0)); let (n, d) = (c * c, 4.0 * k * k * k); let (a, b) = (n / gcd(n, d), d / gcd(n, d)); let show = if b == 1.0 { format!("{}\\pi^2", co(a)) } else { format!("\\frac{{{}\\pi^2}}{{{}}}", co(a), js(b)) }; let v = n * PI * PI / d;
    one(t!(r"The region between the curve $y=\frac{${c}}{x^2+${k * k}}$ and the $x$-axis, for all $x\geq0$, is turned through $2\pi$ radians about the $x$-axis. Find the exact volume of the solid."), num(format!("{a}*pi^2/{b}")).show(&show), ms![t!(r"B1 $V=\pi\int_0^{\infty}\frac{${c * c}}{(x^2+${k * k})^2}\,dx$"), t!(r"M1 Substitutes $x=${co(k)}\tan\theta$, so that $x^2+${k * k}=${co(k * k)}\sec^2\theta$"), t!(r"A1 $V=${fr(c * c, k * k * k)}\pi\int_0^{\frac{\pi}{2}}\cos^2\theta\,d\theta$").replace("V=1\\pi", "V=\\pi"), r"M1 $\cos^2\theta=\frac{1}{2}(1+\cos2\theta)$", r"M1 The limit is now $\frac{\pi}{2}$ in place of infinity", t!(r"A1 $${show}$")], eq_tol(PI * integrate(|t| c * c / (k * k + (k * t.tan()).powi(2)).powi(2) * k / t.cos().powi(2), 0.0, PI / 2.0 - 1e-7), v, 1e-4))
}
fn heart(r: &mut Rng) -> Q {
    let a = r.int(1.0, 6.0); let q = a * a; let card = move |t: f64| a * (1.0 + t.cos()); let half = r.bool();
    let far = p_("Find the exact greatest distance of a point on the cardioid from the initial line.", num(format!("{}*sqrt(3)/4", 3.0 * a)).show(t!(r"\frac{${3.0 * a}\sqrt{3}}{4}")), ms![t!(r"M1 $y=r\sin\theta=${co(a)}(\sin\theta+\sin\theta\cos\theta)$, and $\frac{dy}{d\theta}=0$"), r"M1 $2\cos^2\theta+\cos\theta-1=0$, so $\cos\theta=\frac{1}{2}$", t!(r"A1 $\theta=\frac{\pi}{3}$, and the distance is $\frac{${3.0 * a}\sqrt{3}}{4}$")]);
    let y = eq((0..4000).map(|i| { let t = i as f64 * PI / 4000.0; card(t) * t.sin() }).fold(0.0, f64::max), 3.0 * a * 3f64.sqrt() / 4.0);
    if half { let v = q * (2.0 + PI / 4.0);
        qs(t!(r"The cardioid $r=${co(a)}(1+\cos\theta)$ and the circle $r=${a}$ are drawn on the same axes, for $-\pi<\theta\leq\pi$."), vec![p_("Find the exact area of the region inside the cardioid but outside the circle.", num(format!("{q}*(2+pi/4)")).show(t!(r"${co(q)}\left(2+\frac{\pi}{4}\right)")), ms![r"B1 They meet when $\cos\theta=0$, at $\theta=\pm\frac{\pi}{2}$", t!(r"M1 $\frac{1}{2}\int_{-\frac{\pi}{2}}^{\frac{\pi}{2}}\left(${co(q)}(1+\cos\theta)^2-${q}\right)d\theta$"), t!(r"M1 $=\frac{${q}}{2}\int(2\cos\theta+\cos^2\theta)\,d\theta$, and uses $\cos^2\theta=\frac{1}{2}(1+\cos2\theta)$"), r"A1 $2\sin\theta+\frac{\theta}{2}+\frac{1}{4}\sin2\theta$", t!(r"A1 $${co(q)}\left(2+\frac{\pi}{4}\right)$")]), far], y && eq(0.5 * integrate(|t| card(t).powi(2) - q, -PI / 2.0, PI / 2.0), v))
    } else { let v = 5.0 * PI * q / 4.0;
        qs(t!(r"The cardioid $r=${co(a)}(1+\cos\theta)$ and the circle $r=${3.0 * a}\cos\theta$ are drawn on the same axes."), vec![p_("Find the exact area of the region that lies inside both curves.", num(format!("{}*pi/4", 5.0 * q)).show(pit(5.0 * q, 4.0)), ms![r"B1 They meet when $1+\cos\theta=3\cos\theta$, at $\theta=\pm\frac{\pi}{3}$ (and at the pole)", r"M1 The boundary is the cardioid for $0\leq\theta\leq\frac{\pi}{3}$ and the circle for $\frac{\pi}{3}\leq\theta\leq\frac{\pi}{2}$, and there is an equal half below", t!(r"M1 $\int_0^{\frac{\pi}{3}}${co(q)}(1+\cos\theta)^2\,d\theta+\int_{\frac{\pi}{3}}^{\frac{\pi}{2}}${9.0 * q}\cos^2\theta\,d\theta$"), r"M1 Uses $\cos^2\theta=\frac{1}{2}(1+\cos2\theta)$ in both", t!(r"A1 $${pit(5.0 * q, 4.0)}$")]), far], y && eq(integrate(|t| card(t).powi(2), 0.0, PI / 3.0) + integrate(|t| 9.0 * q * t.cos().powi(2), PI / 3.0, PI / 2.0), v)) }
}
fn hypint(r: &mut Rng) -> Q {
    let (a, b, c): (f64, f64, f64) = r.pick(&[(3.0, 4.0, 5.0), (4.0, 3.0, 5.0), (5.0, 12.0, 13.0), (12.0, 5.0, 13.0), (8.0, 15.0, 17.0), (6.0, 8.0, 10.0), (8.0, 6.0, 10.0), (15.0, 8.0, 17.0)]); let v = (b * c + a * a * ((b + c) / a).ln()) / 2.0; let ln = frs(b + c, a); let show = t!(r"${fr(b * c, 2.0)}+${fr(a * a, 2.0)}\ln ${fr(b + c, a)}");
    one(t!(r"Find the exact value of $\int_0^{${b}}\sqrt{x^2+${a * a}}\,dx$, using a hyperbolic substitution. Give your answer in terms of a natural logarithm."), num(format!("{}+{}*ln({ln})", b * c / 2.0, a * a / 2.0)).show(&show), ms![t!(r"M1 $x=${a}\sinh u$, so $\sqrt{x^2+${a * a}}=${a}\cosh u$ and $dx=${a}\cosh u\,du$"), t!(r"A1 $${a * a}\int\cosh^2u\,du$"), r"M1 $\cosh^2u=\frac{1}{2}(1+\cosh2u)$", t!(r"A1 $${fr(a * a, 2.0)}\left[u+\sinh u\cosh u\right]$"), t!(r"M1 At the top limit $\sinh u=${fr(b, a)}$, $\cosh u=${fr(c, a)}$ and $u=\ln\left(${fr(b, a)}+${fr(c, a)}\right)$"), t!(r"A1 $${show}$")], eq(integrate(|x| (x * x + a * a).sqrt(), 0.0, b), v))
}
fn reson(r: &mut Rng) -> Q {
    let (k, m, a, b) = (r.int(1.0, 5.0), r.nz(-3.0, 4.0), r.nz(-4.0, 5.0), r.nz(-3.0, 4.0)); let c = 2.0 * k * m; let y = move |x: f64| a * (k * x).cos() + (b + m * x) * (k * x).sin(); let kx = format!("{}x", co(k)); let show = t!(r"${co(a)}\cos ${kx}+(${b}${sc(m)}x)\sin ${kx}");
    qs(t!(r"$\frac{d^2y}{dx^2}+${co(k * k)}y=${co(c)}\cos ${kx}$, and when $x=0$, $y=${a}$ and $\frac{dy}{dx}=${b * k}$."), vec![
        p_("Find $y$ in terms of $x$.", expr(format!("{a}*cos({k}x)+({b}+({m})*x)*sin({k}x)")).lo(0.1).hi(3.0).pre("y=").show(&show), ms![t!(r"B1 Complementary function $A\cos ${kx}+B\sin ${kx}$"), t!(r"M1 The usual trial function is already part of this, so tries $x(P\cos ${kx}+Q\sin ${kx})$"), t!(r"A1 $${2.0 * k}Q\cos ${kx}-${2.0 * k}P\sin ${kx}=${co(c)}\cos ${kx}$, so $P=0$ and $Q=${m}$"), t!(r"M1 $A=${a}$ from the value of $y$"), t!(r"M1 $${co(k)}B=${b * k}$ from the gradient. The particular integral adds nothing there"), t!(r"A1 $y=${show}$")]),
        p_("Describe what happens to $y$ as $x$ becomes large.", mcq(r, "It swings from side to side, further and further each time", vec!["It swings from side to side by the same amount each time".into(), "It swings from side to side and dies away".into(), "It grows without ever changing sign".into()]), ms![t!(r"B1 The term $${co(m)}x\sin ${kx}$ swings with a size that keeps growing: this is resonance")]),
    ], [0.3, 1.1, 2.0].iter().all(|x| eq_tol(deriv2(y, *x) + k * k * y(*x), c * (k * x).cos(), 1e-4)) && eq(y(0.0), a) && eq_tol(deriv(y, 0.0), b * k, 1e-5))
}
fn intfac(r: &mut Rng) -> Q {
    let (k, j) = (r.pick(&[2.0, 4.0, 6.0, 8.0, 10.0]), r.below(3)); let (ct, cs, xs, xt, xv): (String, String, &str, &str, f64) = match j { 0 => (js(-k / 2.0), js(-k / 2.0), "pi/6", r"\frac{\pi}{6}", PI / 6.0), 1 => (format!("-{}\\sqrt{{3}}", co(k / 2.0)), format!("-{}*sqrt(3)", k / 2.0), "pi/3", r"\frac{\pi}{3}", PI / 3.0), _ => (format!("-{}\\sqrt{{2}}", co(k / 2.0)), format!("-{}*sqrt(2)", k / 2.0), "pi/4", r"\frac{\pi}{4}", PI / 4.0) }; let c = val(&cs); let y = move |x: f64| k * x.sin() * x.cos() + c * x.cos(); let ctc = if ct == "-1" { "-".to_string() } else { ct.clone() }; let show = t!(r"${k}\sin x\cos x${ctc}\cos x");
    qs(t!(r"$\cos x\frac{dy}{dx}+y\sin x=${k}\cos^3x$ for $0\leq x<\frac{\pi}{2}$, and $y=${ct}$ when $x=0$."), vec![
        p_("Find $y$ in terms of $x$.", expr(format!("{k}*sin(x)*cos(x)+({cs})*cos(x)")).lo(0.05).hi(1.4).pre("y=").show(&show), ms![r"M1 Divides by $\cos x$: the integrating factor is $e^{\int\tan x\,dx}=\sec x$", t!(r"M1 $\frac{d}{dx}(y\sec x)=${k}\cos x$"), t!(r"A1 $y\sec x=${k}\sin x+c$"), t!(r"A1 $y=${show}$")]),
        p_("Find the exact value of $x$ at which $y=0$.", num(xs).pre("x=").show(xt), ms![r"M1 $\cos x$ is not 0 in this range, so the other factor is", t!(r"A1 $x=${xt}$")]),
    ], [0.2f64, 0.7, 1.2].iter().all(|x| eq_tol(x.cos() * deriv(y, *x) + y(*x) * x.sin(), k * x.cos().powi(3), 1e-5)) && eq(1.0 + y(xv), 1.0))
}
fn esin(r: &mut Rng) -> Q {
    let a = r.pick(&[-4.0, -3.0, -2.0, 2.0, 3.0, 4.0, 5.0]); let (c2, c3, c4) = ((a * a, 2.0), (a * a * a - a, 6.0), (pw(a, 4.0) - 4.0 * a * a, 24.0)); let f = move |x: f64| (a * x.sin()).exp(); let p = move |x: f64| 1.0 + a * x + c2.0 / 2.0 * x * x + c3.0 / 6.0 * x.powi(3) + c4.0 / 24.0 * x.powi(4);
    qs(t!(r"$f(x)=e^{${co(a)}\sin x}$"), vec![
        p_("The Maclaurin series of $f(x)$ begins $1+px+qx^2+rx^3+sx^4$. Find the coefficients, and enter $(p,q,r,s)$.", pt(vals![a, frs(c2.0, c2.1), frs(c3.0, c3.1), frs(c4.0, c4.1)]), ms![r"M1 $\sin x=x-\frac{x^3}{6}+\cdots$ goes into the series for $e^u$", t!(r"M1 $u=${co(a)}x${sg(-a / a.abs())}\frac{${a.abs()}x^3}{6}$, and works out $\frac{u^2}{2}$, $\frac{u^3}{6}$ and $\frac{u^4}{24}$ as far as $x^4$").replace("+1\\frac", "+\\frac").replace("-1\\frac", "-\\frac"), t!(r"A1 $p=${a}$ and $q=${fr(c2.0, c2.1)}$"), t!(r"A1 $r=${fr(c3.0, c3.1)}$"), t!(r"A1 $s=${fr(c4.0, c4.1)}$. The term $\frac{u^2}{2}$ also gives some of this")]),
        p_(t!(r"Hence find $\lim_{x\to0}\frac{f(x)-1${sc(-a)}x}{x^2}$."), num(frs(c2.0, c2.1)), ms!["M1 Everything before the $x^2$ term cancels", t!(r"A1 $${fr(c2.0, c2.1)}$")]),
    ], (f(0.01) - p(0.01)).abs() < 1e-7 * a.abs().powi(3) && (f(0.01) - p(0.01)).abs() < 1e-10 * a.abs().powi(5) * 2.0)
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn v3(r: &mut Rng, k: f64) -> [f64; 3] { [r.nz(-k, k), r.nz(-k, k), r.nz(-k, k)] }
fn skew(r: &mut Rng) -> Q {
    let (a, b, u, v) = r.until(|r| (v3(r, 5.0), v3(r, 5.0), v3(r, 3.0), v3(r, 3.0)), |(a, b, u, v)| { let n = cross3(*u, *v); let s = dot(&n, &n); let w = plus(*b, a.map(|x| -x)); s > 0.0 && isSq(s) && dot(&w, &n) != 0.0 }); let n = cross3(u, v); let w = plus(b, a.map(|x| -x)); let (top, bot) = (dot(&w, &n).abs(), hyp(&n)); let cs = dot(&u, &v).abs() / (hyp(&u) * hyp(&v)); let an = cs.acos() * DEG; let col = |a: [f64; 3]| column(&a.iter().map(|x| js(*x)).collect::<Vec<_>>());
    let g = { let mut g = 0.0; for x in n { g = if g == 0.0 { x.abs() } else { gcd(g, x) }; } if g == 0.0 { 1.0 } else { g } }; let m = n.map(|x| if x == 0.0 { 0.0 } else { x / g });
    qs(t!(r"Two lines have equations $\mathbf{r}=${col(a)}+\lambda${col(u)}$ and $\mathbf{r}=${col(b)}+\mu${col(v)}$."), vec![
        p_("Find the exact shortest distance between the lines.", num(frs(top, bot)), ms!["M1 Finds a vector that is perpendicular to both directions, by solving two equations", t!(r"A1 For example $${col(m)}$"), "M1 Takes a vector from any point of one line to any point of the other", "M1 Finds the size of its component along the perpendicular", t!(r"A1 $${fr(top, bot)}$")]),
        p_("Find the acute angle between their directions, to 1 decimal place.", num(an).dp(1.0).unit("°"), ms![t!(r"M1 $\cos\theta=\frac{${dot(&u, &v).abs()}}{\sqrt{${dot(&u, &u)}}\sqrt{${dot(&v, &v)}}}$"), t!(r"A1 $${dp(an, 1.0)}°$")]),
    ], { let d2 = |l: f64, m: f64| (0..3).map(|i| (a[i] + l * u[i] - b[i] - m * v[i]).powi(2)).sum::<f64>(); let (uu, vv, uv) = (dot(&u, &u), dot(&v, &v), dot(&u, &v)); let (p, q) = (dot(&w, &u), dot(&w, &v)); let den = uu * vv - uv * uv; let l = (p * vv - q * uv) / den; let m = (p * uv - q * uu) / den; eq(d2(l, m), (top / bot).powi(2)) })
}
fn mirror(r: &mut Rng) -> Q {
    let n = r.pick(&[[1.0, 2.0, 2.0], [2.0, -1.0, 2.0], [2.0, 2.0, -1.0], [1.0, -2.0, 2.0], [2.0, 3.0, 6.0], [2.0, -3.0, 6.0], [1.0, 4.0, 8.0], [4.0, 4.0, 7.0]]); let l = hyp(&n); let p = [r.nz(-6.0, 7.0), r.nz(-6.0, 7.0), r.nz(-6.0, 7.0)]; let t = r.pick(&[-2.0, -1.0, 1.0, 2.0]); let d = dot(&n, &p) - t * l * l; let f = [0, 1, 2].map(|i| p[i] - t * n[i]); let q = [0, 1, 2].map(|i| p[i] - 2.0 * t * n[i]); if d == 0.0 { return Q::retry(); } let c = |v: [f64; 3]| format!("({},{},{})", js(v[0]), js(v[1]), js(v[2]));
    let zs = t!(r"${co(n[0])}x${sc(n[1])}y${sc(n[2])}z=${d}");
    qs(t!(r"The plane $\Pi$ has equation $${zs}$, and $P$ is the point $${c(p)}$."), vec![
        p_(r"Find the point of $\Pi$ that is closest to $P$.", pt(vals![f[0], f[1], f[2]]), ms![r"M1 The line through $P$ perpendicular to $\Pi$ has the direction of the normal", t!(r"M1 Puts its general point into the equation of the plane: $${dot(&n, &p)}+${l * l}t=${d}$"), t!(r"A1 $t=${-t}$"), t!(r"A1 $${c(f)}$")]),
        p_(r"Find the reflection of $P$ in $\Pi$.", pt(vals![q[0], q[1], q[2]]), ms!["M1 Goes the same distance again on the other side", t!(r"A1 $${c(q)}$")]),
        p_("Find the distance from $P$ to its reflection.", num(2.0 * t.abs() * l), ms![t!(r"M1 $${2.0 * t.abs()}$ times the length of the normal, $${l}$"), t!(r"A1 $${2.0 * t.abs() * l}$")]),
    ], eq(dot(&n, &f), d) && eq(dot(&n, &q) + dot(&n, &p), 2.0 * d) && eq(hyp(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]), 2.0 * t.abs() * l))
}
fn coupled(r: &mut Rng) -> Q {
    let (l, m, p, q) = (r.int(-3.0, 3.0), r.int(-4.0, 3.0), r.nz(-3.0, 3.0), r.nz(-3.0, 3.0)); if l <= m || p == q || l == 0.0 || m == 0.0 { return Q::retry(); } let b = (l - m) / (p - q); let a = l - b * p; let d = (l * p - m * q) / (p - q); let c = (l - d) * p; if [a, b, c, d].iter().any(|x| !is_int(*x) || *x == 0.0) { return Q::retry(); } let (s, t) = (r.nz(-3.0, 5.0), r.nz(-3.0, 5.0)); let (x0, y0) = (s + t, p * s + q * t); if x0 == 0.0 || y0 == 0.0 { return Q::retry(); }
    let sx = t!(r"${ex(s, l, true)}${ex(t, m, false)}"); let sy = t!(r"${ex(p * s, l, true)}${ex(q * t, m, false)}");
    let x = move |u: f64| s * (l * u).exp() + t * (m * u).exp(); let y = move |u: f64| p * s * (l * u).exp() + q * t * (m * u).exp();
    qs(t!(r"The variables $x$ and $y$ satisfy $\frac{dx}{dt}=${co(a)}x${sc(b)}y$ and $\frac{dy}{dt}=${co(c)}x${sc(d)}y$. When $t=0$, $x=${x0}$ and $y=${y0}$."), vec![
        p_(r"Find constants $a$ and $b$ such that $\frac{d^2x}{dt^2}+a\frac{dx}{dt}+bx=0$. Enter $(a,b)$.", pt(vals![-(l + m), l * m]), ms!["M1 Differentiates the first equation with respect to $t$", "M1 Uses both equations to get rid of $\\frac{dy}{dt}$ and then of $y$", t!(r"A1 $a=${-(l + m)}$ and $b=${l * m}$")]),
        p_("Find $x$ in terms of $t$.", expr(format!("({s})*e^({l}t)+({t})*e^({m}t)")).vars(&["t"]).lo(0.0).hi(1.0).pre("x=").show(&sx), ms![t!(r"M1 The auxiliary equation has roots $${l}$ and $${m}$"), t!(r"M1 Uses $x=${x0}$ and $\frac{dx}{dt}=${a * x0 + b * y0}$ at $t=0$"), t!(r"A1 $x=${sx}$")]),
        p_("Find $y$ in terms of $t$.", expr(format!("({})*e^({l}t)+({})*e^({m}t)", p * s, q * t)).vars(&["t"]).lo(0.0).hi(1.0).pre("y=").show(&sy), ms!["M1 Rearranges the first equation, instead of starting a new one", t!(r"A1 $y=${sy}$")]),
    ], [0.1, 0.6].iter().all(|u| eq_tol(deriv(x, *u), a * x(*u) + b * y(*u), 1e-5) && eq_tol(deriv(y, *u), c * x(*u) + d * y(*u), 1e-5)))
}
fn halves(r: &mut Rng) -> Q {
    let k = r.int(1.0, 9.0); let n0 = r.pick(&[10.0, 15.0, 20.0, 25.0]); let s = |n: f64| ((n as i32 + 1)..=(2 * n as i32)).map(|r| (r * r) as f64 + k).sum::<f64>(); let f = |n: f64| n * (2.0 * n + 1.0) * (7.0 * n + 1.0) / 6.0 + k * n; let g = |n: f64| (1..=2 * n as i32).map(|r| if r % 2 == 0 { 1.0 } else { -1.0 } * (r * r) as f64).sum::<f64>(); let c = 1.0 + 6.0 * k;
    qs("", vec![
        p_(t!(r"Find $\sum_{r=n+1}^{2n}(r^2+${k})$ in terms of $n$, in the form $\frac{n}{6}(an^2+bn+c)$. Enter $(a,b,c)$."), pt(vals![14.0, 9.0, c]), ms!["M1 The sum to $2n$ minus the sum to $n$", r"M1 $\frac{2n(2n+1)(4n+1)}{6}-\frac{n(n+1)(2n+1)}{6}$", t!(r"M1 There are $n$ terms, so the constant adds $${co(k)}n$"), t!(r"A1 $\frac{n}{6}(14n^2+9n+${c})$")]),
        p_(r"Find $-1^2+2^2-3^2+4^2-\cdots+(2n)^2$ in terms of $n$, in its simplest form.", expr("n*(2n+1)").vars(&["n"]).lo(1.0).hi(9.0).show("n(2n+1)"), ms![r"M1 Pairs the terms: $(2r)^2-(2r-1)^2=4r-1$, or takes twice the even squares from all the squares", r"M1 $\sum_{r=1}^{n}(4r-1)=2n(n+1)-n$", "A1 $n(2n+1)$"]),
        p_(t!(r"Hence find $${n0 * 2.0}^2-${n0 * 2.0 - 1.0}^2+${n0 * 2.0 - 2.0}^2-${n0 * 2.0 - 3.0}^2+\cdots+2^2-1^2$."), num(n0 * (2.0 * n0 + 1.0)), ms![t!(r"B1 $n=${n0}$ gives $${n0 * (2.0 * n0 + 1.0)}$")]),
    ], eq(s(7.0), f(7.0)) && eq(f(7.0), 7.0 / 6.0 * (14.0 * 49.0 + 63.0 + c)) && eq(g(n0), n0 * (2.0 * n0 + 1.0)))
}
fn focal(r: &mut Rng) -> Q {
    let (a, p): (f64, f64) = (r.int(1.0, 6.0), r.pick(&[2.0, 3.0, 4.0, 5.0])); let y = |t: f64| 2.0 * a * t; let x = |t: f64| a * t * t; let q = -1.0 / p; let len = a * (p + 1.0 / p).powi(2); let g = p * p;
    qs(t!(r"The parabola $C$ has equation $y^2=${4.0 * a}x$ and focus $S$. The point $P$ is $(${x(p)},${y(p)})$, and the line $PS$ meets $C$ again at $Q$."), vec![
        p_("Find the exact coordinates of $Q$.", pt(vals![frs(a, g), frs(-2.0 * a, p)]), ms![t!(r"B1 $S$ is $(${a},0)$ and $P$ is $(${co(a)}t^2,${2.0 * a}t)$ with $t=${p}$"), "M1 For a chord through the focus, the two values of $t$ multiply to $-1$; or solves the line with the curve", t!(r"A1 $t=-\frac{1}{${p}}$"), t!(r"A1 $\left(${fr(a, g)},${fr(-2.0 * a, p)}\right)$")]),
        p_("Find the exact length of $PQ$.", num(frs(a * (g + 1.0).powi(2), g)), ms![t!(r"M1 Each point is as far from $S$ as from the directrix $x=-${a}$, so $PQ=x_P+x_Q+${2.0 * a}$"), t!(r"A1 $${fr(a * (g + 1.0).powi(2), g)}$")]),
        p_("The tangents to $C$ at $P$ and $Q$ meet at $T$. Find the coordinates of $T$.", pt(vals![-a, frs(a * (g - 1.0), p)]), ms![t!(r"M1 The tangents are $ty=x+${co(a)}t^2$ for the two values of $t$"), t!(r"M1 Solves them together: $y=${co(a)}(t_1+t_2)$ and $x=${co(a)}t_1t_2$"), t!(r"A1 $\left(-${a},${fr(a * (g - 1.0), p)}\right)$, which is on the directrix")]),
    ], eq(hyp(&[x(p) - x(q), y(p) - y(q)]), len) && eq((y(p)) * (x(q) - a), y(q) * (x(p) - a)))
}
fn tsub(r: &mut Rng) -> Q {
    let (a, b, c, d) = r.pick(&[(5.0, 3.0, 4.0, (1.0, 2.0)), (5.0, 4.0, 3.0, (1.0, 3.0)), (13.0, 5.0, 12.0, (2.0, 3.0)), (5.0, -3.0, 4.0, (2.0, 1.0)), (5.0, -4.0, 3.0, (3.0, 1.0)), (13.0, 12.0, 5.0, (1.0, 5.0)), (13.0, -5.0, 12.0, (3.0, 2.0)), (17.0, 8.0, 15.0, (3.0, 5.0)), (17.0, 15.0, 8.0, (1.0, 4.0))]); let k = r.int(1.0, 6.0); let v = 2.0 * k / c * (d.0 / d.1 as f64).atan(); let cf = if 2.0 * k == c { String::new() } else { fr(2.0 * k, c) }; let show = t!(r"${cf}\arctan ${fr(d.0, d.1)}");
    one(t!(r"Use the substitution $t=\tan\frac{x}{2}$ to find the exact value of $\int_0^{\frac{\pi}{2}}\frac{${k}}{${a}${sc(b)}\cos x}\,dx$. Give your answer in terms of $\arctan$."), num(format!("{}*arctan({}/{})", frs(2.0 * k, c), d.0, d.1)).show(&show), ms![r"B1 $\cos x=\frac{1-t^2}{1+t^2}$ and $dx=\frac{2}{1+t^2}\,dt$", t!(r"M1 $\int_0^1\frac{${2.0 * k}}{${a}(1+t^2)${sc(b)}(1-t^2)}\,dt$"), t!(r"A1 $\int_0^1\frac{${2.0 * k}}{${a + b}+${co(a - b)}t^2}\,dt$"), t!(r"M1 The form $\frac{1}{m^2+t^2}$ with $m^2=${fr(a + b, a - b)}$"), t!(r"A1 $${show}$")], eq(integrate(|x| k / (a + b * x.cos()), 0.0, PI / 2.0), v))
}
fn fermat(r: &mut Rng) -> Q {
    let p = r.pick(&[11.0, 13.0, 17.0, 19.0, 23.0]); let a = r.int(2.0, 9.0); let n = r.int(100.0, 999.0); let md = |b: f64, e: f64, m: f64| (0..e as i32).fold(1.0, |x, _| x * b % m); let e = n % (p - 1.0); let v = md(a, n, p); let c = r.int(1.0, p - 1.0); let x = (1..p as i32).map(|x| x as f64).find(|x| (a * x) % p == c).unwrap(); let last = md(7.0, n, 100.0); let inv = (1..p as i32).map(|x| x as f64).find(|x| (a * x) % p == 1.0).unwrap(); if e < 2.0 { return Q::retry(); }
    qs("", vec![
        p_(t!(r"Find the remainder when $${a}^{${n}}$ is divided by $${p}$."), num(v), ms![t!(r"M1 Fermat's little theorem: $${a}^{${p - 1.0}}\equiv1\pmod{${p}}$"), t!(r"M1 $${n}=${p - 1.0}\times${((n - e) / (p - 1.0))}+${e}$, so $${a}^{${n}}\equiv${a}^{${e}}$"), t!(r"A1 $${v}$")]),
        p_(t!(r"Find the least positive integer $x$ for which $${a}x\equiv${c}\pmod{${p}}$."), num(x), ms![t!(r"M1 The multiplicative inverse of $${a}$ is $${inv}$, because $${a}\times${inv}=${a * inv}$"), t!(r"A1 $x\equiv${inv}\times${c}\equiv${x}$")]),
        p_(t!(r"Find the last two digits of $7^{${n}}$, as a number."), num(last), ms![r"M1 $7^4=2401\equiv1\pmod{100}$", t!(r"A1 $7^{${n}}\equiv7^{${n % 4.0}}$, so $${last}$")]),
    ], eq(md(a, e, p), v) && eq(md(7.0, n % 4.0, 100.0), last))
}
fn twice(r: &mut Rng) -> Q {
    let (k, a, b) = (r.int(2.0, 5.0), r.nz(-4.0, 6.0), r.nz(-3.0, 4.0)); let (u1, u2) = ((a + b) * k, (a + 2.0 * b) * k * k); if u1 == 0.0 || u2 == 0.0 { return Q::retry(); } let m = r.int(1.0, 6.0); let c = m * (1.0 - k) * (1.0 - k); let f = |n: f64| (a + b * n) * pw(k, n); let show = t!(r"(${a}${sc(b)}n)${k}^n"); let (w1, w2) = (u1 + m, u2 + m); let full = t!(r"${show}+${m}");
    qs(t!(r"A sequence satisfies $u_{n+2}=${2.0 * k}u_{n+1}-${k * k}u_n+${c}$, with $u_1=${w1}$ and $u_2=${w2}$."), vec![
        p_("Find the constant value that $u_n$ could take for every $n$, if the first terms were chosen to suit.", num(m), ms![t!(r"M1 $\lambda=${2.0 * k}\lambda-${k * k}\lambda+${c}$"), t!(r"A1 $\lambda=${m}$")]),
        p_("Solve the recurrence relation to find $u_n$ in terms of $n$.", expr(format!("({a}+({b})*n)*{k}^n+{m}")).vars(&["n"]).lo(1.0).hi(5.0).pre("u_n=").show(&full), ms![t!(r#"M1 Auxiliary equation $${poly_in(&[1.0, -2.0 * k, k * k], "m")}=0$"#), t!(r"A1 It has the repeated root $${k}$, so $u_n=(A+Bn)${k}^n+${m}$"), t!(r"M1 Uses both given terms: $A+B=${a + b}$ and $A+2B=${a + 2.0 * b}$"), t!(r"A1 $u_n=${full}$")]),
    ], (1..6).all(|n| { let n = n as f64; eq(f(n + 2.0) + m, 2.0 * k * (f(n + 1.0) + m) - k * k * (f(n) + m) + c) }) && eq(f(1.0) + m, w1) && eq(f(2.0) + m, w2))
}
fn split(r: &mut Rng) -> Q {
    let (a, b) = r.until(|r| (r.int(1.0, 5.0), r.int(1.0, 5.0)), |x| x.0 != x.1); let n = r.int(4.0, 9.0); let k = r.int(1.0, n - 1.0); let p = a / (a + b); let v = binPdf(n, p, k); let po = |l: f64, k: f64| (-l).exp() * pw(l, k) / factorial(k); let direct = po(a, k) * po(b, n - k) / po(a + b, n); let none = 1.0 - (-(a + b) / 4.0).exp();
    qs(t!(r"Emails and texts arrive at a phone at random and independently, at mean rates of $${a}$ emails and $${b}$ texts per hour."), vec![
        p_(t!(r"In one hour exactly $${n}$ messages arrive altogether. Find the probability that exactly $${k}$ of them are emails, to 3 significant figures."), num(v).sf(3.0), ms![t!(r"M1 $\frac{P(X=${k})\times P(Y=${n - k})}{P(X+Y=${n})}$"), t!(r"M1 $X+Y\sim\mathrm{Po}(${a + b})$"), t!(r"A1 The exponentials cancel, which leaves the binomial probability for $B\left(${n},${fr(a, a + b)}\right)$"), t!(r"A1 $${sf(v, 3.0)}$")]),
        p_("Find the probability that at least one message arrives in the next 15 minutes, to 3 significant figures.", num(none).sf(3.0), ms![t!(r"M1 The mean for 15 minutes is $${fr(a + b, 4.0)}$"), t!(r"A1 $1-e^{-${(a + b) / 4.0}}=${sf(none, 3.0)}$")]),
    ], eq(v, direct))
}
fn collect(r: &mut Rng) -> Q {
    let n = r.pick(&[3.0, 4.0, 5.0, 6.0]); let h = |n: f64| (1..=n as i32).map(|k| n / k as f64).sum::<f64>(); let (mut t, mut b) = (0.0, 1.0); for k in 1..=n as i32 { let k = k as f64; t = t * k + b; b *= k; let g = gcd(t, b); t /= g; b /= g; } let (t, b) = (t * n / gcd(t * n, b), b / gcd(t * n, b)); let var: f64 = (1..=n as i32).map(|k| { let p = k as f64 / n; (1.0 - p) / (p * p) }).sum(); let terms = (1..=n as i32).rev().map(|k| fr(n, k as f64)).collect::<Vec<_>>().join("+"); let q = factorial(n) / pw(n, n);
    qs(t!(r"Each box of cereal contains one of $${n}$ different toys. Each toy is equally likely, and boxes are independent."), vec![
        p_("Find the exact mean number of boxes needed to collect all of the toys.", num(frs(t, b)), ms!["M1 Splits the wait into stages: the wait for each new toy is geometric", t!(r"M1 With $k$ toys still missing, the chance of a new one is $\frac{k}{${n}}$ and the mean wait is $\frac{${n}}{k}$"), t!(r"M1 $${terms}$"), t!(r"A1 $${fr(t, b)}$")]),
        p_("Find the variance of this number of boxes, to 3 significant figures.", num(var).sf(3.0), ms![r"M1 The stages are independent, so their variances $\frac{1-p}{p^2}$ add", t!(r"A1 $${sf(var, 3.0)}$")]),
        p_(t!(r"Find the probability that the first $${n}$ boxes have all different toys, to 3 significant figures."), num(q).sf(3.0), ms![t!(r"B1 $\frac{${n}!}{${n}^{${n}}}=${sf(q, 3.0)}$")]),
    ], eq(h(n), t / b))
}
fn stick(r: &mut Rng) -> Q {
    let l = r.pick(&[12.0, 20.0, 24.0, 30.0, 40.0, 60.0]); let m = r.int(2.0, 6.0); let a = l * l / 6.0; let v = 2.0 / (m + 1.0);
    qs(t!(r"A stick $${l}$ cm long is snapped at a point chosen at random, so that the distance $X$ cm from one end has a continuous uniform distribution."), vec![
        p_(t!(r"Find the exact probability that the longer piece is more than $${m}$ times as long as the shorter piece."), num(frs(2.0, m + 1.0)), ms![t!(r"M1 One case is $X<\frac{${l}}{${m + 1.0}}$, and the other is the same at the other end"), t!(r"A1 $${fr(2.0, m + 1.0)}$")]),
        p_("The two pieces are the sides of a rectangle. Find the exact mean of its area, in cm².", num(frs(l * l, 6.0)), ms![t!(r"M1 $E(X(${l}-X))=\int_0^{${l}}\frac{x(${l}-x)}{${l}}\,dx$"), t!(r"M1 Or $${l}E(X)-E(X^2)$. It is not $E(X)\times E(${l}-X)$"), t!(r"A1 $${fr(l * l, 6.0)}$")]),
        p_("Find the exact variance of the length of the longer piece.", num(frs(l * l, 48.0)), ms![t!(r"M1 The longer piece is uniform between $${l / 2.0}$ and $${l}$"), t!(r"A1 $\frac{${l / 2.0}^2}{12}=${fr(l * l, 48.0)}$")]),
    ], eq(integrate(|x| x * (l - x) / l, 0.0, l), a) && eq(integrate(|x: f64| if x.max(l - x) > 0.0 { x.max(l - x).powi(2) / l } else { 0.0 }, 0.0, l) - (0.75 * l).powi(2), l * l / 48.0) && v < 1.0)
}
fn bounce(r: &mut Rng) -> Q {
    let m = r.int(1.0, 4.0); let (p, q) = r.pick(&[(1.0, 2.0), (2.0, 3.0), (3.0, 4.0), (3.0, 5.0), (4.0, 5.0), (1.0, 3.0), (2.0, 5.0)]); let e = p / q; let h = 5.0 * m * m / 4.0; let (dn, dd) = (5.0 * m * m * (q * q + p * p), 4.0 * (q * q - p * p)); let (tn, td) = (m * (q + p), 2.0 * (q - p)); let (mut d, mut t, mut v) = (h, m / 2.0, 5.0 * m); for _ in 0..400 { v *= e; d += v * v / 10.0; t += v / 5.0; } let f = r.pick(&[10.0, 100.0]); let n = (1..99).find(|n| pw(e * e, *n as f64) < 1.0 / f).unwrap();
    qs(t!(r"A ball is dropped from a height of $${h}$ m onto a horizontal floor. The coefficient of restitution between the ball and the floor is $${fr(p, q)}$. Take $g=10$ m s⁻²."), vec![
        p_("Find, exactly, the total distance it travels before it comes to rest, in metres.", num(frs(dn, dd)), ms![t!(r"M1 Each speed after a bounce is $${fr(p, q)}$ of the one before, so each height is $${fr(p * p, q * q)}$ of the one before"), t!(r"M1 $${h}+2\times${h}\left(${fr(p * p, q * q)}+\cdots\right)$: every bounce goes up and down"), "M1 Sums the geometric series", t!(r"A1 $${fr(dn, dd)}$ m")]),
        p_("Find, exactly, the total time before it comes to rest, in seconds.", num(frs(tn, td)), ms![t!(r"M1 The first fall takes $${m / 2.0}$ s, and the time in the air shrinks by a factor of $${fr(p, q)}$ each time"), t!(r"M1 $${m / 2.0}+${m}\left(${fr(p, q)}+\cdots\right)$"), t!(r"A1 $${fr(tn, td)}$ s. It bounces infinitely often in a finite time")]),
        p_(t!(r"Find the number of bounces after which it no longer reaches $\frac{1}{${f}}$ of its first height."), num(n as f64), ms![t!(r"M1 $\left(${fr(p * p, q * q)}\right)^n<\frac{1}{${f}}$"), t!(r"A1 $n=${n as f64}$")]),
    ], eq(d, dn / dd) && eq(t, tn / td))
}
fn bungee(r: &mut Rng) -> Q {
    let (k, xn, xd): (f64, f64, f64) = r.pick(&[(4.0, 1.0, 1.0), (12.0, 1.0, 2.0), (1.5, 2.0, 1.0), (7.5, 2.0, 3.0), (24.0, 1.0, 3.0)]); let (l, m) = (r.pick(&[6.0, 12.0, 15.0, 18.0, 24.0]), r.pick(&[40.0, 50.0, 60.0, 80.0])); let g = 9.8; let lam = round(k * m * g, 3.0); let x = l * xn / xd; let v = (2.0 * g * l * (1.0 + 1.0 / (2.0 * k))).sqrt(); let en = |x: f64| m * g * (l + x) - lam * x * x / (2.0 * l); let acc = lam * x / l / m - g;
    qs(t!(r"A person of mass $${m}$ kg steps off a high bridge, tied to it by a light elastic rope of natural length $${l}$ m and modulus of elasticity $${lam}$ N. Treat the person as a particle and ignore air resistance. Take $g=9.8$ m s⁻²."), vec![
        p_("Find how far below the bridge they are when they first stop.", num(l + x).unit("m"), ms![t!(r"M1 Energy, from the bridge to the lowest point: $${m}g(${l}+x)=\frac{${lam}x^2}{2\times${l}}$"), t!(r"A1 $${k}x^2-${2.0 * l}x-${2.0 * l * l}=0$"), t!(r"M1 $x=${x}$, since $x>0$"), t!(r"A1 $${l + x}$ m")]),
        p_("Find their greatest speed, to 3 significant figures.", mech(v, "m s⁻¹"), ms![t!(r"M1 The speed is greatest when the tension balances the weight: $x=\frac{${l}}{${k}}$. This is not where the rope first becomes tight"), t!(r"M1 $\frac{1}{2}v^2=g(${l}+x)-\frac{${lam}x^2}{2\times${l}\times${m}}$"), t!(r"A1 $v=${sf(v, 3.0)}$ m s⁻¹")]),
        p_("Find the size of their acceleration at the lowest point, to 3 significant figures.", mech(acc, "m s⁻²"), ms![t!(r"M1 $T-${m}g=${m}a$ with $T=\frac{${lam}\times${x}}{${l}}$"), t!(r"A1 $${sf(acc, 3.0)}$ m s⁻² upwards")]),
    ], en(x).abs() < 1e-6 * m * g * l && eq(v * v / 2.0, en(l / k) / m))
}
fn slack(r: &mut Rng) -> Q {
    let a: f64 = r.pick(&[0.5, 0.6, 0.8, 1.0, 1.2, 1.5, 2.0]); let (p, q): (f64, f64) = r.pick(&[(1.0, 2.0), (1.0, 3.0), (2.0, 3.0), (1.0, 4.0), (3.0, 4.0), (1.0, 5.0), (2.0, 5.0), (3.0, 5.0)]); let c = p / q; let k = 2.0 + 3.0 * c; let g = 9.8; let u = (k * g * a).sqrt(); let h = a * (1.0 + c); let top = a * (1.0 + c + c * (1.0 - c * c) / 2.0); let v = (g * a * c).sqrt(); let th = c.acos() * DEG;
    qs(t!(r"A particle hangs at rest on a light inextensible string of length $${a}$ m from a fixed point $O$. It is given a horizontal speed of $${sf(u, 4.0)}$ m s⁻¹, chosen so that $u^2=${fr(3.0 * p + 2.0 * q, q)}ga$ with $a=${a}$. Take $g=9.8$ m s⁻²."), vec![
        p_("Find the angle that the string makes with the upward vertical at the moment it goes slack, to 1 decimal place.", num(th).dp(1.0).unit("°"), ms![r"M1 Energy: $v^2=u^2-2ga(1+\cos\theta)$, where $\theta$ is measured from the upward vertical", r"M1 Towards $O$: $T+mg\cos\theta=\frac{mv^2}{a}$", r"M1 $T=0$ gives $v^2=ga\cos\theta$", t!(r"A1 $\cos\theta=${fr(p, q)}$, so $\theta=${dp(th, 1.0)}°$")]),
        p_("Find the greatest height that it reaches above its starting point, to 3 significant figures.", mech(top, "m"), ms![t!(r"B1 The string goes slack $${sf(h, 3.0)}$ m above the start"), t!(r"M1 From there it is a projectile, with speed $${sf(v, 3.0)}$ m s⁻¹ at $\theta$ to the horizontal"), r"M1 It rises a further $\frac{v^2\sin^2\theta}{2g}$", t!(r"A1 $${sf(top, 3.0)}$ m")]),
    ], eq(u * u - 2.0 * g * h, v * v) && top < 2.0 * a)
}
fn twospeeds(r: &mut Rng) -> Q {
    let (w, a) = (r.pick(&[0.5, 1.0, 2.0, 3.0, 4.0]), r.pick(&[5.0, 10.0, 13.0, 15.0, 17.0, 25.0])); let (x1, x2): (f64, f64) = match a as i32 { 5 => (3.0, 4.0), 10 => (6.0, 8.0), 13 => (5.0, 12.0), 15 => (9.0, 12.0), 17 => (8.0, 15.0), _ => (7.0, 24.0) }; let (v1, v2) = (w * x2, w * x1); let t = 2.0 * PI / w; let per = if w == 0.5 { "4*pi".to_string() } else { frs(2.0, w) + "*pi" }; let half = ((x2 / a).asin() - (x1 / a).asin()) / w;
    qs(t!(r"A particle moves with simple harmonic motion about $O$. Its speed is $${v1}$ m s⁻¹ when it is $${x1}$ m from $O$, and $${v2}$ m s⁻¹ when it is $${x2}$ m from $O$."), vec![
        p_("Find the exact period, in seconds.", num(per).show(if w == 0.5 { "4\\pi".into() } else { pit(2.0, w) }), ms![r"M1 $v^2=\omega^2(a^2-x^2)$ at both places", t!(r"M1 Subtracts: $${v1 * v1 - v2 * v2}=${x2 * x2 - x1 * x1}\omega^2$"), t!(r"A1 $\omega=${w}$"), t!(r"A1 $\frac{2\pi}{${w}}$")]),
        p_("Find the amplitude, in metres.", num(a), ms![t!(r"M1 $a^2=${x1 * x1}+\frac{${v1 * v1}}{${w * w}}$"), t!(r"A1 $a=${a}$")]),
        p_("Find the shortest time it takes to go from one of these places to the other on the same side of $O$, in seconds to 3 significant figures.", num(half).sf(3.0), ms![t!(r"M1 $x=${a}\sin(${co(w)}t)$ from the centre, so uses $\arcsin\frac{${x2}}{${a}}-\arcsin\frac{${x1}}{${a}}$"), t!(r"A1 $${sf(half, 3.0)}$ s")]),
    ], eq(w * w * (a * a - x1 * x1), v1 * v1) && eq(w * w * (a * a - x2 * x2), v2 * v2) && eq(integrate(|x| 1.0 / (w * (a * a - x * x).sqrt()), x1, x2), half) && t > 0.0)
}

pub const LIST: &[T] = &[T("fdt-roots", 4, 'e', rootsum), T("fdt-power", 4, 'e', matpow), T("fdt-line", 4, 'e', invline), T("fdt-sheaf", 4, 'e', sheaf), T("fdt-cosn", 4, 'e', cosn), T("fdt-disc", 4, 'e', disc), T("fdt-apol", 4, 'e', apollo), T("fdt-horn", 4, 'e', horn), T("fdt-heart", 4, 'e', heart), T("fdt-hyp", 4, 'e', hypint), T("fdt-reson", 4, 'e', reson), T("fdt-factor", 4, 'e', intfac), T("fdt-esin", 4, 'e', esin), T("fdt-skew", 4, 'e', skew), T("fdt-mirror", 4, 'e', mirror), T("fdt-pair", 4, 'e', coupled), T("fdt-half", 4, 'e', halves), T("fdt-focal", 4, 'e', focal), T("fdt-tsub", 4, 'e', tsub), T("fdt-fermat", 4, 'e', fermat), T("fdt-twice", 4, 'e', twice), T("fdt-split", 4, 'e', split), T("fdt-toys", 4, 'e', collect), T("fdt-stick", 4, 'e', stick), T("fdt-bounce", 4, 'e', bounce), T("fdt-bungee", 4, 'e', bungee), T("fdt-slack", 4, 'e', slack), T("fdt-shm", 4, 'e', twospeeds)];
pub const HOME: &[(&str, &str)] = &[("fdt-roots", "cp1-4"), ("fdt-power", "cp1-8"), ("fdt-line", "cp1-7"), ("fdt-sheaf", "cp1-6"), ("fdt-cosn", "cp2-1"), ("fdt-disc", "cp1-2"), ("fdt-apol", "fp2-3"), ("fdt-horn", "cp2-4"), ("fdt-heart", "cp2-5"), ("fdt-hyp", "cp2-6"), ("fdt-reson", "cp2-7"), ("fdt-factor", "cp2-7"), ("fdt-esin", "cp2-2"), ("fdt-skew", "cp1-9"), ("fdt-mirror", "cp1-9"), ("fdt-pair", "cp2-8"), ("fdt-half", "cp1-3"), ("fdt-focal", "fp1-2"), ("fdt-tsub", "fp1-5"), ("fdt-fermat", "fp2-1"), ("fdt-twice", "fp2-4"), ("fdt-split", "fs1-2"), ("fdt-toys", "fs1-3"), ("fdt-stick", "fs2-3"), ("fdt-bounce", "fm1-4"), ("fdt-bungee", "fm1-3"), ("fdt-slack", "fm2-1"), ("fdt-shm", "fm2-5")];
