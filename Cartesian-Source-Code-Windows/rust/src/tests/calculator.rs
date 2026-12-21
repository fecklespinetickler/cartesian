//! The calculator finds values and nothing else: no rearranging, expanding or factorising.
use crate::calc::*;
use crate::json::J;
fn plain(h: &str) -> String { let (mut o, mut on) = (String::new(), true); for c in h.chars() { match c { '<' => on = false, '>' => on = true, c if on => o.push(c), _ => {} } } o.replace(['\u{a0}', ' '], "") }
fn list(v: &[&str]) -> J { J::Arr(v.iter().map(|s| J::from(*s)).collect()) }
/// A result as "exact|decimal", or the message when there is none.
fn say(r: &J) -> String { if r.get("err").is_null() { format!("{}|{}", plain(r.get("h").s()), plain(r.get("t").s())) } else { r.get("err").s().into() } }
fn s(t: &str) -> String { say(&sci(&obj! { "s" => t, "ans" => 5.0 })) }

#[test]
fn calculations() {
    for (t, want) in [("1/3+1/4", "712|0.583333333333"), ("0.1+0.2", "310|0.3"), ("√(8)", "22|2.82842712475"), ("√(2)/2", "22|0.707106781187"), ("(1+√(5))/2", "1+52|1.61803398875"), ("arcsin(1)", "π2|1.57079632679"), ("3π/4", "3π4|2.35619449019"), ("2^10", "|1024"), ("5!", "|120"), ("nCr(10,3)", "|120"), ("nPr(5,2)", "|20"), ("log_(2)(8)", "|3"), ("abs(-4)", "|4"), ("cbrt(27)", "|3"), ("((32)^(1/5))", "|2"), ("e^(2)", "|7.38905609893"), ("2(3+4", "|14"), ("Ans^2", "|25"), ("1.5e3", "|1500"),
        ("int(x^2, x, 0, 3)", "|9"), ("int(1/x, x, 1, 2)", "|0.69314718056"), ("int(1/(1+x^2), x, 0, 1)", "π4|0.7853981634"), ("int(e^(-x^2), x, 0, 1)", "|0.74682413281"), ("sum(n^2, n, 1, 10)", "|385"), ("prod(n, n, 1, 5)", "|120"), ("deriv(x^3, x, 2)", "|12"), ("deriv(sin(x), x, 0)", "|1"), ("2int(x, x, 0, 1)+1", "|2"), ("sum(int(x, x, 0, n), n, 1, 3)", "|7"), ("int(t^2, t, 0, deriv(x^2, x, 1))", "83|2.6666666667")] { let g = s(t); println!("{t}: {g}"); assert_eq!(g, want, "{t}"); }
    for t in ["1/0", "√(-4)", "x+1", "int(1/x, x, -1, 1)", "int(x, x, , 2)", "deriv(abs(x), x, 0)", "(", "2+", "ln(0)", "sum(n, n, 1, 10^9)"] { assert!(!sci(&obj! { "s" => t }).get("err").s().is_empty() || s(t).contains("rror"), "{t}: {}", s(t)); }
    let d = |t: &str| say(&sci(&obj! { "s" => t, "deg" => true })); assert_eq!(d("sin(30)"), "12|0.5"); assert_eq!(d("arctan(1)"), "|45"); assert_eq!(d("tan(90)"), "Maths error: undefined"); assert_eq!(d("cos(45)"), "22|0.707106781187");
    let mut r = crate::maths::Rng::new(3); for _ in 0..3000 { let v = r.next() * 40.0 - 20.0; if let Some(t) = exact(v, 2e-13) { panic!("{v} is not {t}"); } }
    for (p, q) in [(1.0, 7.0), (-22.0, 7.0), (355.0, 113.0), (1.0, 999.0), (12345.0, 678.0)] { assert!(exact(p / q, 2e-13).unwrap().contains("frac"), "{p}/{q}"); }
}
/// Sums inside sums stop at one shared limit, wherever they are typed, and the next calculation starts afresh.
#[test]
fn too_long() {
    let big = "sum(sum(n*k, n, 1, 20000), k, 1, 20000)"; let long = |r: J| assert!(r.get("err").s().contains("too long"), "{}", r.text()); let t = std::time::Instant::now();
    long(sci(&obj! { "s" => big })); assert_eq!(sci(&obj! { "s" => "sum(sum(n*k, n, 1, 100), k, 1, 100)" }).get("v").n(), 25_502_500.0); long(solve(&obj! { "s" => format!("x={big}") })); long(table(&obj! { "f" => list(&[&format!("x+{big}")]), "from" => "1", "to" => "9", "step" => "1" })); long(sci(&obj! { "s" => format!("prod(int(x*{big}, x, 0, 1), m, 1, 2)") }));
    long(sci(&obj! { "s" => big })); assert!(polynomial(&obj! { "c" => list(&["1", "-5", "6"]) }).get("err").is_null(), "the boxes still work after that"); assert!(sci(&obj! { "s" => "int(int(x*y, x, 0, 1), y, 0, 1)" }).get("err").is_null()); assert!(t.elapsed().as_secs() < 60);
}
#[test]
fn equations() {
    let rows = |r: &J| -> Vec<String> { assert!(r.get("err").is_null(), "{}", r.get("err").s()); r.get("rows").arr().iter().map(|x| plain(x.get("n").s()) + &say(x)).collect() }; let p = |c: &[&str]| polynomial(&obj! { "c" => list(c) });
    assert_eq!(rows(&p(&["1", "-5", "6"])), ["x=|2", "x=|3"]); assert_eq!(rows(&p(&["2", "-5", "-3"])), ["x=−12|−0.5", "x=|3"]); assert_eq!(rows(&p(&["1", "-2", "-1"])), ["x=1−2|−0.414213562373".replace("373", "37"), "x=1+2|2.4142135624".into()]); let r = p(&["1", "-4", "5", "-2"]); assert_eq!(rows(&r), ["x=|1", "x=|2"]); assert_eq!(r.get("rows").at(0).get("note").s(), "repeated root");
    let r = p(&["1", "2", "5"]); assert!(rows(&r).is_empty()); assert_eq!(plain(r.get("cx").at(0).s()), "x=−1±2i"); assert_eq!(plain(r.get("turn").at(0).get("h").s()), "(−1,4)"); assert_eq!(p(&["1", "0", "0", "0", "4"]).get("cx").arr().len(), 2); assert_eq!(rows(&p(&["1", "-6", "13", "-12", "4"])), ["x=|1", "x=|2"]); assert_eq!(rows(&p(&["1", "0", "-5", "0", "6"])).len(), 4); assert_eq!(rows(&p(&["1", "-2√(2)", "2"])).len(), 1); assert_eq!(rows(&p(&["0", "2", "-3"])), ["x=32|1.5"]); assert!(p(&["1", "x"]).get("err").s().contains("numbers"));
    let mut g = crate::maths::Rng::new(5); for _ in 0..400 { let k = 2 + g.below(3); let mut z: Vec<f64> = (0..k).map(|_| g.int(-9.0, 9.0)).collect(); let mut q = vec![3.0]; for r in &z { let mut n = vec![0.0; q.len() + 1]; for (i, c) in q.iter().enumerate() { n[i + 1] += c; n[i] -= c * r; } q = n; } z.sort_by(f64::total_cmp); z.dedup(); let h: Vec<f64> = poly_roots(&q).iter().map(|r| r.0).collect(); assert_eq!(h, z, "{q:?}"); }
    let l = |m: &[&[&str]]| linear(&obj! { "m" => J::Arr(m.iter().map(|r| list(r)).collect()) }); assert_eq!(rows(&l(&[&["2", "1", "7"], &["1", "-1", "2"]])), ["x=|3", "y=|1"]); assert_eq!(rows(&l(&[&["1", "1", "1", "6"], &["1", "-1", "0", "0"], &["2", "0", "-1", "2"]])), ["x=|2", "y=|2", "z=|2"]); assert!(l(&[&["1", "1", "1"], &["2", "2", "2"]]).get("note").s().contains("Endless")); assert!(l(&[&["1", "1", "1"], &["1", "1", "2"]]).get("note").s().contains("contradict"));
    let q = |t: &str, deg: bool| solve(&obj! { "s" => t, "deg" => deg }); let r = |t: &str, deg: bool| { let v = rows(&q(t, deg)); println!("{t}: {v:?}"); v };
    assert_eq!(r("2x+3=11", false), ["x=|4"]); assert_eq!(r("2x^2=5x+3", false), ["x=−12|−0.5", "x=|3"]); assert_eq!(r("sin(x)=0.5", true), ["x=|30°", "x=|150°"]); assert_eq!(r("sin(x)=1", false), ["x=π2|1.5707963268"]); assert_eq!(r("2cos(x)^2-cos(x)-1=0", true), ["x=|0°", "x=|120°", "x=|240°", "x=|360°"]); assert_eq!(r("√(x+3)=x-3", false), ["x=|6"]); assert_eq!(r("√(x-3)=0", false), ["x=|3"]); assert!(r("cos(x)=x", false)[0].contains("0.7390851332")); assert_eq!(r("t^2-2t+1=0", false), ["t=|1"]); assert!(r("e^(2x)=5", false)[0].contains("0.8047189562")); assert_eq!(r("abs(2x-1)=5", false), ["x=|−2", "x=|3"]); assert!(r("1/x=0", false).is_empty()); assert_eq!(r("tan(x)=1", true), ["x=|45°", "x=|225°"]);
    assert!(q("x^2+1=0", false).get("note").s().contains("No solutions")); assert!(q("2(x+1)=2x+2", false).get("note").s().contains("every value")); assert!(q("a x=3", false).get("err").s().contains("one letter")); assert!(q("x<3", false).get("err").s().contains("inequality")); // the letter outside a sine, or inside an inverse one, does not come round again: look everywhere
    assert!(r("x+sin(x)=-3", false)[0].contains("2.1797570665")); assert!(r("arcsin(x)=-0.5", false)[0].contains("0.479425538")); assert!(r("arctan(x)=-45", true)[0].contains("−1")); assert!(q("sin(x)=2", true).get("note").s().contains("360°")); assert!(q("sin(x)=2", false).get("note").s().contains("2π"));
    let v = q("x sin(x)=1", false); assert_eq!(v.get("rows").arr().len(), 2); assert!(v.get("note").s().contains("great many")); let v = q("x sin(x)=1", true); assert!(v.get("err").is_null());
    for t in ["", "=", "x=", "x==2", "3=3", "x^60=1", "x^x=2", "sin(1/x)=0", "ln(ln(ln(x)))=0", "((x", "x!=3"] { q(t, false); }
}
#[test]
fn tables_and_matrices() {
    let t = table(&obj! { "f" => list(&["x^2", "y=1/x"]), "from" => "-1", "to" => "1", "step" => "1/2" }); let r: Vec<String> = t.get("rows").arr().iter().map(|r| r.arr().iter().map(|x| x.s().to_string()).collect::<Vec<_>>().join(" ")).collect(); assert_eq!(r, ["−1 1 −1", "−0.5 0.25 −2", "0 0 error", "0.5 0.25 2", "1 1 1"]); for (a, b, c) in [("0", "1", "0"), ("2", "1", "1"), ("0", "9999", "1"), ("", "1", "1")] { assert!(!table(&obj! { "f" => list(&["x"]), "from" => a, "to" => b, "step" => c }).get("err").s().is_empty()); }
    let m = |r: &[&[&str]]| J::Arr(r.iter().map(|x| list(x)).collect()); let go = |op: &str, a: J, b: J| { let r = matrix(&obj! { "op" => op, "a" => a, "b" => b }); if r.get("err").is_null() { plain(r.get("h").s()) } else { r.get("err").s().to_string() } }; let a = || m(&[&["1", "2"], &["3", "4"]]); let b = || m(&[&["0", "1"], &["1", "0"]]);
    assert_eq!(go("mul", a(), b()), "(2143)"); assert_eq!(go("det", a(), b()), "−2"); assert_eq!(go("inv", a(), b()), "(−2132−12)"); assert_eq!(go("add", a(), b()), "(1344)"); assert_eq!(go("t", a(), b()), "(1324)"); assert!(go("inv", m(&[&["1", "2"], &["2", "4"]]), b()).contains("no inverse")); assert!(go("mul", a(), m(&[&["1", "2", "3"]])).contains("cannot")); assert_eq!(go("det", m(&[&["2", "0", "1"], &["1", "3", "2"], &["1", "1", "1"]]), b()), "0"); assert_eq!(go("square", a(), b()), "(7101522)");
}
#[test]
fn distributions() {
    let d = |k: &str, v: &[&str], i: usize| { let r = dist(&obj! { "k" => k, "v" => list(v) }); assert!(r.get("err").is_null(), "{}", r.get("err").s()); r.get("rows").at(i).get("v").s().to_string() };
    assert_eq!(d("bin", &["20", "0.3", "5"], 1), "0.416371"); assert_eq!(d("inv", &["0", "1", "0.95"], 0), "1.64485"); assert_eq!(d("nor", &["0", "1", "-∞", "1.96"], 0), "0.975002"); assert_eq!(d("poi", &["3", "2"], 1), "0.42319"); assert_eq!(d("geo", &["1/6", "3"], 0), "0.115741"); assert_eq!(d("neg", &["3", "0.5", "5"], 0), "0.1875"); assert_eq!(d("chi", &["5", "0.05"], 0), "11.0705"); assert_eq!(d("chi", &["8", "0.01"], 0), "20.0902"); assert!(!dist(&obj! { "k" => "bin", "v" => list(&["2.5", "0.3", "1"]) }).get("err").s().is_empty());
}
#[cfg(feature = "fm")]
#[test]
fn complex_numbers() { for (t, w) in [("(1+i)(2-3i)", "|5−i"), ("(1+i)^8", "|16"), ("1/(1+i)", "12−12i|0.5−0.5i"), ("√(-4)+i", "|3i"), ("abs(3+4i)", "|5"), ("i^2", "|−1"), ("e^(iπ)", "|−1")] { assert_eq!(s(t), w, "{t}"); } assert!(plain(sci(&obj! { "s" => "1+i" }).get("polar").s()).ends_with("π4")); }
#[cfg(not(feature = "fm"))]
#[test]
fn real_numbers_only() { assert!(s("1+i").contains("no value")); }
