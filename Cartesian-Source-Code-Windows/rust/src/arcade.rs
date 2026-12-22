//! Minigames: short rounds of one skill each. Rust makes the rounds and keeps the scores; ui/arcade.js plays them.
use crate::edition::FM;
use crate::expr::{ev, parse, texOf, Env};
use crate::json::J;
use crate::maths::*;
use crate::mathml::{mathml, rich};
use crate::state::*;
use std::f64::consts::PI;

/// id, name, what you do, levels to beat before it opens
pub const GAMES: [(&str, &str, &str, usize); 21] = [
    ("pairs", "Pairs", "Turn over two cards at a time and match each piece of maths with its partner.", 0),
    ("order", "Number line", "Tap five values from smallest to largest. No calculator.", 0),
    ("tf", "True or false", "Sixty seconds of statements. Some are always true, and some only look it.", 1),
    ("curve", "Curve match", "See a curve, choose its equation.", 2),
    ("slip", "Spot the slip", "One line of working is wrong. Find it.", 3),
    ("target", "Make the target", "Four numbers, four operations, one target.", 5),
    ("rapid", "Quick fire", "Sixty seconds of sums. Type each answer as fast as you can.", 0),
    ("rain", "Prime rain", "Numbers are falling. Catch the primes, and leave everything else alone.", 0),
    ("bigger", "Which is bigger?", "Two numbers, no calculator, one minute.", 0),
    ("snake", "Sequence snake", "Steer the snake to the next term, and the next, and the next.", 1),
    ("merge", "Powers of two", "Slide the tiles. Two equal powers join, and the index goes up by one.", 1),
    ("dial", "Unit circle", "Point to the angle, with nothing but the axes to help.", 2),
    ("guess", "Hidden equation", "Eight signs, six guesses. Every guess has to be a true sum.", 2),
    ("ball", "Ballpark", "Estimate it. Being close is all that counts.", 3),
    ("golf", "Vector golf", "Get to the hole in as few vectors as you can.", 3),
    ("aim", "Tangent by eye", "Turn the line until it just touches the curve.", 4),
    ("level", "Level the hill", "Set the flat line so that it has the same area under it as the curve.", 4),
    ("cloud", "An eye for r", "Look at the scatter diagram. How strong is the correlation?", 5),
    ("lights", "Lights out", "Each press flips a light and its neighbours. Turn them all off.", 6),
    ("hanoi", "Towers of Hanoi", "Move the tower. There is a formula for the fewest moves.", 6),
    ("digits", "Know your digits", "How far can you go without a mistake?", 7),
];
/// The most XP one game can give, and all of them together in a day.
const MOST: f64 = 40.0;
const DAILY: f64 = 200.0;

// ---------------------------------------------------------------- pairs
type Deck = (&'static str, &'static [(&'static str, &'static str)]);
const DECKS: &[Deck] = if FM { &DECKS_FM } else { &DECKS_A };
const DECKS_A: [Deck; 7] = [
    ("Derivatives", &[("\\frac{d}{dx}\\sin x", "\\cos x"), ("\\frac{d}{dx}\\cos x", "-\\sin x"), ("\\frac{d}{dx}\\tan x", "\\sec^2 x"), ("\\frac{d}{dx}\\ln x", "\\frac{1}{x}"), ("\\frac{d}{dx}e^{2x}", "2e^{2x}"), ("\\frac{d}{dx}x^3", "3x^2"), ("\\frac{d}{dx}\\sqrt{x}", "\\frac{1}{2\\sqrt{x}}"), ("\\frac{d}{dx}\\frac{1}{x}", "-\\frac{1}{x^2}"), ("\\frac{d}{dx}2^x", "2^x\\ln 2"), ("\\frac{d}{dx}\\sec x", "\\sec x\\tan x"), ("\\frac{d}{dx}x e^x", "(x+1)e^x")]),
    ("Integrals", &[("\\int \\cos x\\,dx", "\\sin x+c"), ("\\int \\sin x\\,dx", "-\\cos x+c"), ("\\int \\frac{1}{x}\\,dx", "\\ln|x|+c"), ("\\int e^{3x}\\,dx", "\\frac{1}{3}e^{3x}+c"), ("\\int \\sec^2 x\\,dx", "\\tan x+c"), ("\\int x^2\\,dx", "\\frac{1}{3}x^3+c"), ("\\int \\frac{1}{x^2}\\,dx", "-\\frac{1}{x}+c"), ("\\int \\tan x\\,dx", "\\ln|\\sec x|+c"), ("\\int \\cos 2x\\,dx", "\\frac{1}{2}\\sin 2x+c"), ("\\int 4\\,dx", "4x+c")]),
    ("Trig identities", &[("\\sin^2 x+\\cos^2 x", "1"), ("1+\\tan^2 x", "\\sec^2 x"), ("1+\\cot^2 x", "\\text{cosec}\\,^2 x"), ("2\\sin x\\cos x", "\\sin 2x"), ("2\\cos^2 x-1", "\\cos 2x"), ("\\frac{\\sin x}{\\cos x}", "\\tan x"), ("\\frac{1}{\\sin x}", "\\text{cosec}\\, x"), ("\\frac{2\\tan x}{1-\\tan^2 x}", "\\tan 2x"), ("\\cos\\left(\\frac{\\pi}{2}-x\\right)", "\\sin x"), ("\\frac{\\cos x}{\\sin x}", "\\cot x")]),
    ("Exact values", &[("\\sin\\frac{\\pi}{6}", "\\frac{1}{2}"), ("\\cos\\frac{\\pi}{6}", "\\frac{\\sqrt{3}}{2}"), ("\\tan\\frac{\\pi}{4}", "1"), ("\\tan\\frac{\\pi}{3}", "\\sqrt{3}"), ("\\sin\\frac{\\pi}{4}", "\\frac{\\sqrt{2}}{2}"), ("\\cos\\pi", "-1"), ("\\sin\\pi", "0"), ("\\tan\\frac{\\pi}{6}", "\\frac{\\sqrt{3}}{3}"), ("\\cos\\frac{2\\pi}{3}", "-\\frac{1}{2}"), ("\\sec\\frac{\\pi}{3}", "2")]),
    ("Logs and powers", &[("\\log a+\\log b", "\\log ab"), ("\\log a-\\log b", "\\log\\frac{a}{b}"), ("3\\log a", "\\log a^3"), ("\\log_2 8", "3"), ("e^{\\ln 5}", "5"), ("\\ln 1", "0"), ("27^{2/3}", "9"), ("16^{-1/2}", "\\frac{1}{4}"), ("\\sqrt{x^3}", "x^{3/2}"), ("\\log_3\\frac{1}{9}", "-2"), ("a^2\\times a^3", "a^5")]),
    ("Formulas", &[("\\text{arc length}", "r\\theta"), ("\\text{sector area}", "\\frac{1}{2}r^2\\theta"), ("\\text{triangle area}", "\\frac{1}{2}ab\\sin C"), ("n\\text{th arithmetic term}", "a+(n-1)d"), ("n\\text{th geometric term}", "ar^{n-1}"), ("\\text{sum to infinity}", "\\frac{a}{1-r}"), ("\\text{Newton–Raphson}", "x_n-\\frac{f(x_n)}{f'(x_n)}"), ("\\text{discriminant}", "b^2-4ac"), ("\\text{integration by parts}", "uv-\\int v\\,du"), ("\\text{product rule}", "u'v+uv'")]),
    ("Statistics and mechanics", &[("\\text{Binomial mean}", "np"), ("\\text{Binomial variance}", "np(1-p)"), ("P(A|B)", "\\frac{P(A\\cap B)}{P(B)}"), ("P(A')", "1-P(A)"), ("\\text{resultant force}", "ma"), ("\\text{greatest friction}", "\\mu R"), ("\\text{weight}", "mg"), ("\\text{final velocity}", "u+at"), ("\\text{displacement}", "ut+\\frac{1}{2}at^2"), ("\\text{standardised value}", "\\frac{x-\\mu}{\\sigma}"), ("\\text{moment}", "Fd")]),
];
const DECKS_FM: [Deck; 7] = [
    ("Hyperbolic functions", &[("\\cosh x", "\\frac{e^x+e^{-x}}{2}"), ("\\sinh x", "\\frac{e^x-e^{-x}}{2}"), ("\\cosh^2 x-\\sinh^2 x", "1"), ("2\\sinh x\\cosh x", "\\sinh 2x"), ("1-\\tanh^2 x", "\\text{sech}^2 x"), ("\\text{arsinh}\\,x", "\\ln\\left(x+\\sqrt{x^2+1}\\right)"), ("\\text{artanh}\\,x", "\\frac{1}{2}\\ln\\frac{1+x}{1-x}"), ("\\frac{d}{dx}\\cosh 2x", "2\\sinh 2x"), ("\\frac{d}{dx}\\text{arsinh}\\,x", "\\frac{1}{\\sqrt{1+x^2}}"), ("\\sinh 0", "0")]),
    ("Complex numbers", &[("i^2", "-1"), ("(1+i)^2", "2i"), ("|3+4i|", "5"), ("\\arg i", "\\frac{\\pi}{2}"), ("\\arg(1+i)", "\\frac{\\pi}{4}"), ("e^{i\\pi}+1", "0"), ("z z^*", "|z|^2"), ("z+z^*", "2\\,\\text{Re}(z)"), ("(\\cos\\theta+i\\sin\\theta)^n", "\\cos n\\theta+i\\sin n\\theta"), ("\\frac{1}{i}", "-i"), ("\\arg(zw)", "\\arg z+\\arg w")]),
    ("Series", &[("\\sum_{r=1}^{n}1", "n"), ("\\sum_{r=1}^{n}r", "\\frac{1}{2}n(n+1)"), ("\\sum_{r=1}^{n}r^2", "\\frac{1}{6}n(n+1)(2n+1)"), ("\\sum_{r=1}^{n}r^3", "\\frac{1}{4}n^2(n+1)^2"), ("\\frac{1}{r(r+1)}", "\\frac{1}{r}-\\frac{1}{r+1}"), ("1+x+\\frac{x^2}{2!}+\\cdots", "e^x"), ("x-\\frac{x^3}{3!}+\\cdots", "\\sin x"), ("1-\\frac{x^2}{2!}+\\cdots", "\\cos x"), ("x-\\frac{x^2}{2}+\\frac{x^3}{3}-\\cdots", "\\ln(1+x)")]),
    ("Matrices", &[("\\det\\begin{pmatrix}a&b\\\\c&d\\end{pmatrix}", "ad-bc"), ("(AB)^{-1}", "B^{-1}A^{-1}"), ("\\begin{pmatrix}0&-1\\\\1&0\\end{pmatrix}", "\\text{turn }90^\\circ\\text{ about }O"), ("\\begin{pmatrix}1&0\\\\0&-1\\end{pmatrix}", "\\text{reflect in the }x\\text{-axis}"), ("\\begin{pmatrix}0&1\\\\1&0\\end{pmatrix}", "\\text{reflect in }y=x"), ("\\begin{pmatrix}2&0\\\\0&2\\end{pmatrix}", "\\text{enlarge, factor }2"), ("\\det A=0", "A\\text{ is singular}"), ("AA^{-1}", "I"), ("\\det AB", "\\det A\\times\\det B")]),
    ("Roots of polynomials", &[("\\alpha+\\beta", "-\\frac{b}{a}"), ("\\alpha\\beta", "\\frac{c}{a}"), ("\\alpha^2+\\beta^2", "(\\alpha+\\beta)^2-2\\alpha\\beta"), ("\\frac{1}{\\alpha}+\\frac{1}{\\beta}", "\\frac{\\alpha+\\beta}{\\alpha\\beta}"), ("\\alpha\\beta\\gamma", "-\\frac{d}{a}"), ("(\\alpha-\\beta)^2", "(\\alpha+\\beta)^2-4\\alpha\\beta"), ("\\alpha\\beta\\gamma\\delta", "\\frac{e}{a}"), ("\\alpha^3+\\beta^3", "(\\alpha+\\beta)^3-3\\alpha\\beta(\\alpha+\\beta)")]),
    ("Calculus and polar curves", &[("\\int\\frac{1}{\\sqrt{1-x^2}}\\,dx", "\\arcsin x+c"), ("\\int\\frac{1}{1+x^2}\\,dx", "\\arctan x+c"), ("\\int\\sinh x\\,dx", "\\cosh x+c"), ("\\text{polar area}", "\\frac{1}{2}\\int r^2\\,d\\theta"), ("\\text{volume about the }x\\text{-axis}", "\\pi\\int y^2\\,dx"), ("r=3", "\\text{circle, centre }O"), ("\\theta=\\frac{\\pi}{4}", "\\text{half-line from }O"), ("\\text{mean value of }f", "\\frac{1}{b-a}\\int_a^b f(x)\\,dx"), ("\\frac{d}{dx}\\arctan x", "\\frac{1}{1+x^2}"), ("r^2", "x^2+y^2")]),
    ("Differential equations", &[("y''=-9y", "A\\cos 3x+B\\sin 3x"), ("y''=9y", "Ae^{3x}+Be^{-3x}"), ("y''-2y'+y=0", "(A+Bx)e^x"), ("y''+2y'+5y=0", "e^{-x}(A\\cos 2x+B\\sin 2x)"), ("y'=3y", "Ae^{3x}"), ("y'+\\frac{2}{x}y=x", "\\text{multiply by }x^2"), ("y'=2x", "x^2+c"), ("\\ddot{x}=-\\omega^2x", "\\text{simple harmonic motion}")]),
];
fn pairs(r: &mut Rng) -> J { let (name, d) = r.pick(DECKS); let d = r.shuffle(d.to_vec()); let mut c: Vec<J> = vec![]; for (i, (a, b)) in d.into_iter().take(8).enumerate() { for t in [a, b] { c.push(obj! { "p" => i, "h" => mathml(t) }); } } obj! { "deck" => name, "cards" => r.shuffle(c) } }

// ---------------------------------------------------------------- number line
const VALUES: &[&str] = if FM { &["sinh(1)", "cosh(1)", "tanh(1)", "cosh(0)", "sinh(0)", "e", "pi", "pi/4", "√(2)", "√(3)", "√(5)", "√(10)", "ln(2)", "ln(3)", "ln(10)", "pi^2/6", "1/e", "artanh(0.5)", "arsinh(1)", "arcosh(2)", "e^(-2)", "5!/60", "-tanh(2)", "-ln(2)", "cosh(2)", "√(2)-1", "pi/2", "-√(3)", "3/2", "e^2/2", "-pi/4"] }
    else { &["√(2)", "√(3)", "√(5)", "√(10)", "√(7)", "pi", "pi/2", "pi/3", "e", "e^2", "1/e", "ln(2)", "ln(3)", "ln(10)", "sin(pi/6)", "sin(pi/3)", "cos(pi/4)", "tan(pi/3)", "cos(pi)", "log(50)", "log(2)", "log(0.1)", "2^1.5", "8^(1/3)", "9/4", "5/3", "7/8", "-2/3", "-√(2)", "-ln(2)", "cos(2pi/3)", "√(17)", "2√(3)", "pi^2", "10^0.5", "e-3", "4-√(6)", "3^(-1)", "16^(3/4)", "1/√(2)"] };
fn order(r: &mut Rng) -> J { J::Arr((0..6).map(|_| loop { let v: Vec<(&str, f64)> = r.shuffle(VALUES.to_vec()).into_iter().take(5).map(|s| (s, crate::expr::val_str(s))).collect(); let mut n: Vec<f64> = v.iter().map(|x| x.1).collect(); n.sort_by(f64::total_cmp); if n.windows(2).all(|w| w[1] - w[0] > 0.09) && n[4] - n[0] < 14.0 { break J::Arr(v.into_iter().map(|(s, n)| obj! { "h" => mathml(&texOf(s)), "n" => n, "d" => dp(n, 2.0) }).collect()); } }).collect()) }

// ---------------------------------------------------------------- true or false: statement, is it true, why
const FACTS: &[(&str, bool, &str)] = if FM { &FACTS_FM } else { &FACTS_A };
const FACTS_A: [(&str, bool, &str); 48] = [
    ("$(a+b)^2=a^2+b^2$", false, "The middle term $2ab$ is missing."), ("$\\sqrt{x^2}=|x|$", true, "A square root is never negative."), ("$\\sqrt{a^2+b^2}=a+b$", false, "Try $a=3$, $b=4$: it is 5, not 7."), ("If $x^2=9$ then $x=3$.", false, "$x=-3$ works too."), ("$\\log(a+b)=\\log a+\\log b$", false, "$\\log a+\\log b=\\log ab$."), ("$\\ln e^x=x$", true, "Logs undo powers of the same base."), ("$\\sin 2x=2\\sin x$", false, "$\\sin 2x=2\\sin x\\cos x$."), ("$\\frac{d}{dx}e^x=e^x$", true, "It is its own gradient."),
    ("$\\frac{d}{dx}(uv)=\\frac{du}{dx}\\frac{dv}{dx}$", false, "Use the product rule, $u'v+uv'$."), ("A quadratic with a negative discriminant has no real roots.", true, "$\\sqrt{b^2-4ac}$ is not real."), ("$1$ is a prime number.", false, "A prime has exactly two factors."), ("$\\int\\frac{1}{x}\\,dx=\\ln|x|+c$", true, "The power rule fails at $-1$, and this takes its place."), ("$x^2+1>0$ for every real $x$.", true, "A square is at least 0."), ("$n^2+n$ is even for every whole number $n$.", true, "$n(n+1)$: one of two neighbours is even."), ("$n^2+n+41$ is prime for every whole number $n$.", false, "$n=41$ gives a multiple of 41."), ("The sum of two irrational numbers is irrational.", false, "$\\sqrt{2}+(-\\sqrt{2})=0$."),
    ("$\\tan 90^\\circ$ is undefined.", true, "$\\cos 90^\\circ=0$, so it divides by zero."), ("$\\cos(-x)=\\cos x$", true, "Cosine is symmetrical about the $y$-axis."), ("$\\sin(-x)=\\sin x$", false, "$\\sin(-x)=-\\sin x$."), ("$f(x+2)$ moves the graph 2 to the right.", false, "It moves 2 to the left."), ("$f(2x)$ squashes the graph horizontally, by scale factor $\\frac{1}{2}$.", true, "Each point is reached in half the distance."), ("If $f'(a)=0$, there is always a turning point at $x=a$.", false, "$x^3$ is flat at 0 without turning."), ("$a^0=1$ for every $a\\neq 0$.", true, "$a^n\\div a^n=a^0$."), ("$\\frac{1}{a+b}=\\frac{1}{a}+\\frac{1}{b}$", false, "Try $a=b=1$."),
    ("$\\sum_{n=1}^{\\infty}\\left(\\frac{1}{2}\\right)^n=1$", true, "$\\frac{1/2}{1-1/2}=1$."), ("A geometric series with $r=-0.9$ converges.", true, "$|r|<1$."), ("A geometric series with $r=-1.1$ converges.", false, "$|r|>1$, so the terms grow."), ("$0.\\dot{9}=1$", true, "It is the sum $\\frac{9}{10}+\\frac{9}{100}+\\cdots$"), ("Two events that cannot both happen are independent.", false, "One happening tells you the other did not."), ("$P(A\\cup B)=P(A)+P(B)$ always.", false, "Take away $P(A\\cap B)$."), ("Half of a Normal distribution is above its mean.", true, "It is symmetrical."), ("Correlation shows that one thing causes the other.", false, "A third thing may cause both."),
    ("A $p$-value below the significance level means $H_0$ is certainly false.", false, "It is evidence, not proof."), ("An object at constant velocity has no resultant force on it.", true, "$F=ma$ with $a=0$."), ("Friction always equals $\\mu R$.", false, "Only when it is about to slip, or slipping."), ("At the top of its flight, a projectile’s acceleration is zero.", false, "It is $g$ downwards throughout."), ("A heavier ball falls faster when there is no air resistance.", false, "Both accelerate at $g$."), ("$\\pi$ radians is $180^\\circ$.", true, "Half a turn."), ("$\\frac{d}{dx}\\sin x=\\cos x$ when $x$ is in degrees.", false, "It needs radians."), ("$\\sec x=\\frac{1}{\\cos x}$", true, "That is what it means."),
    ("$\\text{cosec}\\, x=\\frac{1}{\\cos x}$", false, "$\\text{cosec}\\, x=\\frac{1}{\\sin x}$."), ("$2^{10}>1000$", true, "It is 1024."), ("$e<3$", true, "$e\\approx 2.718$."), ("$\\sqrt{2}+\\sqrt{3}=\\sqrt{5}$", false, "The left is about 3.15."), ("$\\frac{x^2-4}{x-2}=x+2$ for every $x$.", false, "The left has no value at $x=2$."), ("A circle’s tangent is perpendicular to the radius where they meet.", true, "Always."), ("If $a>b$ then $-a>-b$.", false, "Multiplying by $-1$ turns the sign round."), ("$|a+b|\\leq|a|+|b|$", true, "The triangle inequality."),
];
const FACTS_FM: [(&str, bool, &str); 40] = [
    ("$\\cosh x\\geq 1$ for every real $x$.", true, "Its lowest point is $(0,1)$."), ("$\\cosh^2 x+\\sinh^2 x=1$", false, "It is a minus sign: $\\cosh^2 x-\\sinh^2 x=1$."), ("$\\sinh(-x)=-\\sinh x$", true, "It is an odd function."), ("$\\frac{d}{dx}\\cosh x=-\\sinh x$", false, "It is $+\\sinh x$."), ("$-1<\\tanh x<1$", true, "It has asymptotes at $\\pm 1$."), ("$|z+w|=|z|+|w|$", false, "Only when they point the same way."), ("$|zw|=|z||w|$", true, "Moduli multiply."), ("$\\arg(zw)=\\arg z\\times\\arg w$", false, "Arguments add."),
    ("Complex roots of a real polynomial come in conjugate pairs.", true, "So there is an even number of them."), ("A cubic with real coefficients has at least one real root.", true, "The other two may be a conjugate pair."), ("$\\sqrt{-4}\\times\\sqrt{-9}=6$", false, "$2i\\times 3i=-6$."), ("$i^{100}=1$", true, "100 is a multiple of 4."), ("$AB=BA$ for matrices.", false, "Order matters."), ("$\\det(AB)=\\det A\\det B$", true, "Area scale factors multiply."), ("$\\det(A+B)=\\det A+\\det B$", false, "Try $A=B=I$: 4, not 2."), ("$(AB)^{-1}=A^{-1}B^{-1}$", false, "The order swaps: $B^{-1}A^{-1}$."),
    ("If $\\det A=0$, then $A$ has no inverse.", true, "It is singular."), ("$\\det(2A)=2\\det A$ for a $2\\times 2$ matrix.", false, "Both directions stretch, so it is 4 times."), ("The origin is an invariant point of every matrix transformation.", true, "$M\\mathbf{0}=\\mathbf{0}$."), ("$\\sum_{r=1}^{n}r^3=\\left(\\sum_{r=1}^{n}r\\right)^2$", true, "Both are $\\frac{1}{4}n^2(n+1)^2$."), ("$\\sum_{r=1}^{n}r^2=\\left(\\sum_{r=1}^{n}r\\right)^2$", false, "For $n=2$: 5 and 9."), ("$\\mathbf{a}\\cdot\\mathbf{b}=0$ means the vectors are parallel.", false, "It means perpendicular."), ("Two planes in 3D either meet in a line or are parallel.", true, "There is no third way."), ("Skew lines never meet and are not parallel.", true, "That is what skew means."),
    ("$r=2\\cos\\theta$ is a circle.", true, "$x^2+y^2=2x$."), ("In polar coordinates, $\\theta=\\frac{\\pi}{4}$ is a circle.", false, "It is a half-line."), ("$\\int_0^1\\frac{1}{x}\\,dx$ converges.", false, "$\\ln x\\to-\\infty$ as $x\\to 0$."), ("$\\int_1^\\infty\\frac{1}{x^2}\\,dx=1$", true, "$\\left[-\\frac{1}{x}\\right]$ from 1 upwards."), ("The Maclaurin series of $e^x$ works for every $x$.", true, "It converges everywhere."), ("The Maclaurin series of $\\ln(1+x)$ works at $x=2$.", false, "Only for $-1<x\\leq 1$."), ("$e^{i\\theta}$ has modulus 1 when $\\theta$ is real.", true, "It lies on the unit circle."), ("The cube roots of 1 add up to 0.", true, "They are evenly spread round a circle."),
    ("An induction proof can leave out the base case.", false, "Without it nothing starts."), ("$3^n-1$ is even for every positive integer $n$.", true, "Odd minus 1."), ("A 2nd order equation with a repeated root $m$ has solution $Ae^{mx}+Be^{mx}$.", false, "It needs $(A+Bx)e^{mx}$."), ("In simple harmonic motion the speed is greatest at the centre.", true, "All the energy is kinetic there."), ("Critical damping overshoots and swings back and forth.", false, "That is light damping."), ("$\\text{arcosh}\\,x$ is defined for $x<1$.", false, "$\\cosh$ never goes below 1."), ("$z+z^*$ is always real.", true, "It is $2\\,\\text{Re}(z)$."), ("$|z-3|=2$ is a circle with centre 3 and radius 2.", true, "Every point is 2 from 3."),
];
fn facts(r: &mut Rng) -> J { J::Arr(r.shuffle(FACTS.to_vec()).into_iter().map(|(t, ok, w)| obj! { "h" => rich(t), "ok" => ok, "why" => rich(w) }).collect()) }

// ---------------------------------------------------------------- curve match: families that are easy to mix up. "r=" is polar
const CURVES: &[&[&str]] = if FM { &[&["cosh(x)", "sinh(x)", "tanh(x)", "sech(x)", "e^x/2"], &["artanh(x)", "arsinh(x)", "arcosh(x)", "arctan(x)"], &["r=1+cos(t)", "r=1-cos(t)", "r=1+sin(t)", "r=1-sin(t)"], &["r=2cos(t)", "r=2sin(t)", "r=2", "r=2cos(2t)"], &["r=3cos(2t)", "r=3sin(2t)", "r=3cos(3t)", "r=3sin(3t)"], &["e^(-x)sin(3x)", "e^(-x)cos(3x)", "e^(x/2)sin(3x)", "sin(3x)"], &["2cosh(x)-3", "cosh(x)", "-cosh(x)", "cosh(2x)"], &["x/(x^2-4)", "1/(x^2-4)", "x^2/(x^2-4)", "1/(x^2+1)"], &["abs(x^2-4)", "x^2-4", "abs(x)-4", "4-x^2"], &["coth(x)", "cosech(x)", "1/x", "tanh(x)"], &["r=t/2", "r=1.5+cos(t)", "r=3", "r=3cos(t)"], &["sin(x)/x", "x sin(x)", "sin(x)", "cos(x)/x"]] }
    else { &[&["x^2-3", "x^2+3", "(x-3)^2", "(x+3)^2", "3-x^2"], &["x^3", "x^3-4x", "4x-x^3", "x^4-4x^2"], &["sin(x)", "cos(x)", "-sin(x)", "-cos(x)"], &["2sin(x)", "sin(2x)", "sin(x/2)", "sin(x)+2"], &["e^x", "e^(-x)", "-e^x", "ln(x)", "e^x-2"], &["ln(x)", "ln(x+2)", "ln(-x)", "2ln(x)", "-ln(x)"], &["1/x", "-1/x", "1/x^2", "1/x+2", "1/(x-2)"], &["abs(x)", "abs(x-2)", "abs(x)-2", "abs(x^2-3)", "2-abs(x)"], &["√(x)", "√(x+3)", "√(-x)", "-√(x)", "cbrt(x)"], &["tan(x)", "sec(x)", "cosec(x)", "cot(x)"], &["(x-1)(x+2)^2", "(x+1)(x-2)^2", "(x-1)^2(x+2)", "-(x-1)(x+2)^2"], &["(x+1)/(x-2)", "(x-1)/(x+2)", "x/(x-2)", "2/(x-2)"], &["e^(-x^2)", "1/(1+x^2)-2", "1-x^2", "cos(x)-1"], &["arcsin(x)", "arccos(x)", "arctan(x)", "x^3"]] };
/// Points of a curve in pieces, broken where it jumps or leaves the picture.
fn trace(s: &str) -> Vec<J> {
    let polar = s.strip_prefix("r="); let e = parse(polar.unwrap_or(s)).unwrap(); let (lo, hi, n) = if polar.is_some() { (0.0, 2.0 * PI, 360) } else { (-6.0, 6.0, 600) }; let mut o: Vec<Vec<J>> = vec![vec![]]; let mut last = f64::NAN;
    for i in 0..=n { let t = lo + (hi - lo) * i as f64 / n as f64; let y = ev(&e, &Env::of(&[("x", t), ("t", t)])); let (x, y) = if polar.is_some() { if y < -1e-9 { (f64::NAN, 0.0) } else { (y * t.cos(), y * t.sin()) } } else { (t, y) }; if !(x.is_finite() && y.is_finite()) || y.abs() > 40.0 || (y - last).abs() > 9.0 { if !o.last().unwrap().is_empty() { o.push(vec![]); } } if x.is_finite() && y.is_finite() && y.abs() <= 40.0 { o.last_mut().unwrap().push(J::Arr(vec![J::Num(round(x, 3.0)), J::Num(round(y, 3.0))])); } last = y; }
    o.into_iter().filter(|p| p.len() > 1).map(J::Arr).collect()
}
fn curves(r: &mut Rng) -> J { let f = r.shuffle(CURVES.to_vec()); J::Arr(f.into_iter().take(8).map(|f| { let v = r.shuffle(f.to_vec()); let v = &v[..4]; let k = r.below(4); obj! { "pts" => trace(v[k]), "polar" => v[k].starts_with("r="), "ok" => k, "opts" => v.iter().map(|s| mathml(&if s.starts_with("r=") { polar_tex(s) } else { format!("y={}", texOf(s)) })).collect::<Vec<_>>() } }).collect()) }
/// The polar equations, written out so that θ is never confused with the t in a function's name.
fn polar_tex(s: &str) -> String { let t = s[2..].replace("cos(t)", "\\cos\\theta").replace("sin(t)", "\\sin\\theta").replace("cos(2t)", "\\cos 2\\theta").replace("sin(2t)", "\\sin 2\\theta").replace("cos(3t)", "\\cos 3\\theta").replace("sin(3t)", "\\sin 3\\theta").replace("t/2", "\\frac{\\theta}{2}"); format!("r={t}") }

// ---------------------------------------------------------------- spot the slip: working with one wrong line. Later lines follow from it
type Slip = (String, Vec<String>, usize, String);
fn slips(r: &mut Rng) -> Vec<Slip> {
    let s = |x: &str| x.to_string(); let a = r.int(2.0, 7.0); let b = r.int(2.0, 9.0); let c = r.int(2.0, 5.0); let n = r.int(3.0, 6.0); let mut v: Vec<Slip> = vec![
        (format!("Expand $(x+{a})^2-x^2$."), vec![format!("$(x+{a})^2-x^2$"), format!("$=x^2+{}-x^2$", a * a), format!("$={}$", a * a)], 1, format!("$(x+{a})^2=x^2+{}x+{}$.", 2.0 * a, a * a)),
        (format!("Solve $x^2={a}x$."), vec![format!("$x^2={a}x$"), format!("Divide both sides by $x$: $x={a}$"), format!("So the only solution is $x={a}$")], 1, s("Dividing by $x$ loses the solution $x=0$.")),
        (format!("Differentiate $y=x^{n}e^x$."), vec![format!("Let $u=x^{n}$ and $v=e^x$"), format!("$u'={n}{}$ and $v'=e^x$", pow(n - 1.0)), format!("$\\frac{{dy}}{{dx}}=u'v'={n}{}e^x$", pow(n - 1.0))], 2, s("The product rule is $u'v+uv'$.")),
        (format!("Solve ${a}-2x>{}$.", a + 2.0 * b), vec![format!("${a}-2x>{}$", a + 2.0 * b), format!("$-2x>{}$", 2.0 * b), format!("$x>-{b}$")], 2, s("Dividing by a negative number turns the sign round.")),
        (format!("Simplify $\\log {a}+\\log {b}$."), vec![format!("$\\log {a}+\\log {b}$"), format!("$=\\log({a}+{b})$"), format!("$=\\log {}$", a + b)], 1, format!("Adding logs multiplies: $\\log {}$.", a * b)),
        (format!("Find $\\int (2x+1)^{n}\\,dx$."), vec![format!("Raise the power: $(2x+1)^{}$", n + 1.0), format!("Divide by the new power: $\\frac{{(2x+1)^{}}}{}$", n + 1.0, br(n + 1.0)), format!("Add a constant: $\\frac{{(2x+1)^{}}}{}+c$", n + 1.0, br(n + 1.0))], 1, s("Divide by 2 as well, the number in front of $x$.")),
        (s("Solve $\\sin x=\\frac{1}{2}$ for $0\\leq x\\leq 360^\\circ$."), vec![s("$x=\\arcsin\\frac{1}{2}=30^\\circ$"), s("The other solution is $360^\\circ-30^\\circ$"), s("$x=30^\\circ$ or $330^\\circ$")], 1, s("For sine it is $180^\\circ-30^\\circ=150^\\circ$.")),
        (format!("Find the gradient of $y={a}x^3$ at $x={c}$."), vec![format!("$\\frac{{dy}}{{dx}}={}x^2$", 3.0 * a), format!("At $x={c}$: $({}\\times {c})^2$", 3.0 * a), format!("$={}$", (3.0 * a * c).powi(2))], 1, s("Only $x$ is squared, not the number in front.")),
        (format!("Complete the square for $x^2+{}x+{b}$.", 2.0 * a), vec![format!("Half of ${}$ is ${a}$", 2.0 * a), format!("$(x+{a})^2+{b}$"), format!("So the turning point is $(-{a},{b})$")], 1, format!("Take away ${a}^2$: $(x+{a})^2{}$.", sg(b - a * a))),
        (format!("$X\\sim B({}, 0.5)$. Find $P(X\\geq 4)$.", 2.0 * n), vec![s("$P(X\\geq 4)=1-P(X\\leq 4)$"), s("Use the cumulative tables for $P(X\\leq 4)$"), s("Subtract it from 1")], 0, s("It should be $1-P(X\\leq 3)$, or 4 is left out.")),
        (format!("A car slows from {} to 0 m s⁻¹ in {c} s. How far does it go?", 2.0 * a * c), vec![format!("$u={}$, $v=0$, $t={c}$", 2.0 * a * c), format!("$a=\\frac{{v-u}}{{t}}=-{}$", 2.0 * a), format!("$s=ut-\\frac{{1}}{{2}}at^2={}+{}$", 2.0 * a * c * c, a * c * c), format!("$s={}$ m", 3.0 * a * c * c)], 2, s("The formula is $s=ut+\\frac{1}{2}at^2$, and $a$ is already negative.")),
        (format!("Solve $2^x={}$.", 8.0 * a + 1.0), vec![format!("$\\log 2^x=\\log {}$", 8.0 * a + 1.0), format!("$x\\log 2=\\log {}$", 8.0 * a + 1.0), format!("$x=\\log {}-\\log 2$", 8.0 * a + 1.0)], 2, s("Divide by $\\log 2$, do not subtract it.")),
    ];
    if FM { v = vec![
        (format!("Find $|{}+{}i|$.", 3.0 * c, 4.0 * c), vec![format!("$|z|^2=({})^2+({}i)^2$", 3.0 * c, 4.0 * c), format!("$={}-{}$", 9.0 * c * c, 16.0 * c * c), format!("$=-{}$", 7.0 * c * c)], 0, s("Use the real numbers $x$ and $y$: $|z|^2=x^2+y^2$.")),
        (format!("Find $\\arg(-{a}+{a}i)$."), vec![format!("$\\tan\\theta=\\frac{{{a}}}{{-{a}}}=-1$"), s("$\\theta=-\\frac{\\pi}{4}$"), s("So $\\arg z=-\\frac{\\pi}{4}$")], 1, s("The point is in the second quadrant, so it is $\\frac{3\\pi}{4}$.")),
        (format!("Find the inverse of $\\begin{{pmatrix}}{a}&1\\\\{}&1\\end{{pmatrix}}$.", a - 1.0), vec![format!("$\\det={a}\\times 1-1\\times {}=1$", a - 1.0), format!("Swap ${a}$ and $1$"), format!("$\\begin{{pmatrix}}1&1\\\\{}&{a}\\end{{pmatrix}}$", a - 1.0)], 2, s("The other two entries change sign.")),
        (s("Simplify $(AB)^{-1}A$."), vec![s("$(AB)^{-1}=A^{-1}B^{-1}$"), s("$(AB)^{-1}A=A^{-1}B^{-1}A$"), s("This cannot be simplified")], 0, s("The order swaps: $(AB)^{-1}=B^{-1}A^{-1}$.")),
        (format!("Find $\\sum_{{r=1}}^{{n}}(r^2+{a})$."), vec![format!("$=\\sum r^2+\\sum {a}$"), format!("$=\\frac{{1}}{{6}}n(n+1)(2n+1)+{a}$")], 1, format!("$\\sum {a}={a}n$: it is added $n$ times.")),
        (format!("The roots of $x^2-{}x+{}=0$ are $\\alpha,\\beta$. Find $\\alpha^2+\\beta^2$.", a + b, a * b), vec![format!("$\\alpha+\\beta={}$ and $\\alpha\\beta={}$", a + b, a * b), s("$\\alpha^2+\\beta^2=(\\alpha+\\beta)^2-\\alpha\\beta$"), format!("$={}$", (a + b) * (a + b) - a * b)], 1, s("It is $(\\alpha+\\beta)^2-2\\alpha\\beta$.")),
        (s("Differentiate $y=\\cosh 2x$."), vec![s("$\\cosh$ behaves like $\\cos$, so it gives $-\\sinh$"), s("The chain rule brings down a 2"), s("$\\frac{dy}{dx}=-2\\sinh 2x$")], 0, s("$\\cosh$ differentiates to $+\\sinh$.")),
        (format!("Solve $y''-{}y'+{}y=0$.", 2.0 * c, c * c), vec![format!("$m^2-{}m+{}=0$", 2.0 * c, c * c), format!("$(m-{c})^2=0$, so $m={c}$ twice"), format!("$y=Ae^{{{c}x}}+Be^{{{c}x}}$")], 2, format!("A repeated root needs $(A+Bx)e^{{{c}x}}$.")),
        (format!("Find the area inside $r={a}$ for $0\\leq\\theta\\leq\\pi$."), vec![s("Area $=\\int r^2\\,d\\theta$"), format!("$=\\int_0^\\pi {}\\,d\\theta$", a * a), format!("$={}\\pi$", a * a)], 0, s("Area is $\\frac{1}{2}\\int r^2\\,d\\theta$.")),
        (s("Find $\\int_1^\\infty\\frac{1}{x}\\,dx$."), vec![s("$=\\left[\\ln x\\right]_1^t$ as $t\\to\\infty$"), s("$=\\ln t-0$"), s("$\\to 0$, so the integral converges")], 2, s("$\\ln t\\to\\infty$, so it diverges.")),
        (format!("Prove by induction that ${}^n-1$ is divisible by {}.", a + 1.0, a), vec![format!("True for $n=1$: ${}-1={a}$", a + 1.0), format!("Assume ${}^k-1={a}M$", a + 1.0), format!("Then ${}^{{k+1}}-1={}({a}M)-1$", a + 1.0, a + 1.0), format!("which is divisible by {a}")], 2, format!("${}^k={a}M+1$, so it is ${}({a}M+1)-1$.", a + 1.0, a + 1.0)),
        (format!("Find $\\mathbf{{a}}\\cdot\\mathbf{{b}}$ for $\\mathbf{{a}}=\\begin{{pmatrix}}{a}\\\\1\\\\-2\\end{{pmatrix}}$, $\\mathbf{{b}}=\\begin{{pmatrix}}{c}\\\\{b}\\\\3\\end{{pmatrix}}$."), vec![format!("Multiply matching parts: ${}$, ${b}$, $-6$", a * c), format!("$\\mathbf{{a}}\\cdot\\mathbf{{b}}=\\begin{{pmatrix}}{}\\\\{b}\\\\-6\\end{{pmatrix}}$", a * c)], 1, format!("Add them: the answer is a number, {}.", a * c + b - 6.0)),
    ]; } v
}
fn pow(n: f64) -> String { if n == 1.0 { "x".into() } else { format!("x^{n}") } }
fn br(n: f64) -> String { format!("{{{n}}}") }
fn slip(r: &mut Rng) -> J { let v = slips(r); J::Arr(r.shuffle(v).into_iter().take(8).map(|(t, l, bad, why)| obj! { "t" => rich(&t), "lines" => l.iter().map(|x| rich(x)).collect::<Vec<_>>(), "bad" => bad, "why" => rich(&why) }).collect()) }

// ---------------------------------------------------------------- make the target
fn target(r: &mut Rng) -> J {
    J::Arr((0..5).map(|round| loop {
        let n: Vec<f64> = (0..4).map(|_| r.int(1.0, if round < 2 { 9.0 } else { 12.0 })).collect(); let mut v: Vec<(f64, String)> = n.iter().map(|x| (*x, js(*x))).collect(); let mut ok = true; let mut mult = 0;
        while v.len() > 1 { v = r.shuffle(v); let (b, a) = (v.pop().unwrap(), v.pop().unwrap()); let k = r.below(4); let y = match k { 0 => a.0 + b.0, 1 => a.0 - b.0, 2 => a.0 * b.0, _ => a.0 / b.0 }; if !is_int(y) || y < 0.0 || (k > 1 && (b.0 == 1.0 || a.0 == 1.0)) || (k == 1 && y == 0.0) { ok = false; break; } if k > 1 { mult += 1; } v.push((y, format!("({} {} {})", a.1, ["+", "−", "×", "÷"][k], b.1))); }
        if !ok || mult == 0 { continue; } let (t, how) = v.pop().unwrap(); if !(10.0..=100.0).contains(&t) || n.contains(&t) { continue; } break obj! { "n" => n, "t" => t, "how" => format!("{} = {}", how[1..how.len() - 1].to_string(), js(t)) };
    }).collect())
}

// ---------------------------------------------------------------- tangent by eye
fn aim(r: &mut Rng) -> J {
    let f: &[&str] = if FM { &["cosh(x)-2", "sinh(x)/2", "2tanh(x)", "arsinh(2x)", "x^3/4-x", "2sin(x)", "e^(x/2)-1", "ln(x+4)", "4/(1+x^2)-1", "x^2/4-2"] } else { &["x^2/3-2", "2-x^2/4", "x^3/6-x", "2sin(x)", "3cos(x)", "e^(x/2)-1", "ln(x+4)", "√(x+5)", "4/(x+5)", "x^3/8"] };
    J::Arr(r.shuffle(f.to_vec()).into_iter().take(6).map(|s| { let g = crate::expr::fn_of(s); let (x, m) = loop { let x = r.int(-24.0, 24.0) / 10.0; let m = deriv(&g, x); if m.abs() < 4.0 && g(x).abs() < 3.0 { break (x, m); } }; obj! { "pts" => trace(s), "x" => x, "y" => g(x), "m" => m, "eq" => mathml(&format!("y={}", texOf(s))), "g" => sf(m, 3.0) } }).collect())
}

/// A fresh round of one game.
pub fn deal(k: &str, r: &mut Rng) -> Option<J> { Some(match k { "pairs" => pairs(r), "order" => order(r), "tf" => facts(r), "curve" => curves(r), "slip" => slip(r), "target" => target(r), "aim" => aim(r), _ => return crate::deals::deal(k, r) }) }
impl App {
    fn beaten(&self) -> usize { self.scope().iter().filter(|c| self.stars(c.id) > 0.0).count() }
    pub fn arc_open(&self, k: &str) -> bool { GAMES.iter().any(|g| g.0 == k && self.beaten() >= g.3) }
    pub fn arc_best(&self, k: &str) -> f64 { self.s.get("best").get(&format!("arc-{k}")).n() }
    /// XP still to be had from minigames today.
    fn arc_left(&self) -> f64 { let d = self.s.get("arcDay"); if d.get("d").n() == today() as f64 { (DAILY - d.get("xp").n()).max(0.0) } else { DAILY } }
    pub fn arc_view(&self) -> J { obj! { "left" => self.arc_left(), "daily" => DAILY, "games" => GAMES.iter().map(|g| obj! { "id" => g.0, "name" => g.1, "about" => g.2, "own" => self.arc_open(g.0), "need" => g.3, "best" => self.arc_best(g.0) }).collect::<Vec<_>>() } }
    pub fn arc_go(&self, k: &str) -> Result<J, String> { if !self.arc_open(k) { return Err("That minigame is still locked.".into()); } let mut r = Rng::new(new_seed()); let g = GAMES.iter().find(|g| g.0 == k).unwrap(); Ok(obj! { "id" => k, "name" => g.1, "about" => g.2, "best" => self.arc_best(k), "d" => deal(k, &mut r) }) }
    /// Keep a score. Every game is scored out of 1000.
    pub fn arc_end(&mut self, k: &str, score: f64) -> Result<J, String> {
        if !self.arc_open(k) { return Err("That minigame is still locked.".into()); } let score = if score.is_finite() { score.clamp(0.0, 1000.0).round() } else { 0.0 }; let was = self.arc_best(k); let new = score > was; if new { self.s.entry("best").set(&format!("arc-{k}"), score); }
        let xp = (score / 1000.0 * MOST).round().min(self.arc_left()); let t = today() as f64; let had = if self.s.get("arcDay").get("d").n() == t { self.s.get("arcDay").get("xp").n() } else { 0.0 }; self.s.set("arcDay", obj! { "d" => t, "xp" => had + xp }); if score > 0.0 { self.count("arc", 1.0); } if xp > 0.0 { self.add_xp(xp); } self.save(); Ok(obj! { "score" => score, "best" => score.max(was), "new" => new && was > 0.0, "xp" => xp, "left" => self.arc_left() })
    }
}
/// Games with a score worth keeping.
pub fn played(a: &App) -> f64 { GAMES.iter().filter(|g| a.arc_best(g.0) > 0.0).count() as f64 }
pub fn sharps(a: &App) -> f64 { GAMES.iter().filter(|g| a.arc_best(g.0) >= 900.0).count() as f64 }
pub fn total(a: &App) -> f64 { GAMES.iter().map(|g| a.arc_best(g.0)).sum() }
pub fn sharp(a: &App) -> f64 { GAMES.iter().map(|g| a.arc_best(g.0)).fold(0.0, f64::max) }

#[cfg(test)]
pub fn check() {
    crate::deals::check(); for seed in 0..300 { let mut r = Rng::new(seed); for g in GAMES { let j = deal(g.0, &mut r).unwrap(); let t = j.text(); assert!(!t.contains("texerr"), "{} {seed}: {}", g.0, &t[t.find("texerr").unwrap()..][..200.min(t.len() - t.find("texerr").unwrap())]); if g.0 == "pairs" { assert_eq!(j.get("cards").arr().len(), 16); } if g.0 == "curve" { for x in j.arr() { assert!(!x.get("pts").arr().is_empty()); assert_eq!(x.get("opts").arr().len(), 4); } } if g.0 == "slip" { for x in j.arr() { assert!((x.get("bad").n() as usize) < x.get("lines").arr().len()); } } } }
    for d in DECKS { assert!(d.1.len() >= 8, "{}", d.0); let mut v: Vec<&str> = d.1.iter().flat_map(|p| [p.0, p.1]).collect(); let n = v.len(); v.sort(); v.dedup(); assert_eq!(v.len(), n, "{} repeats a card", d.0); } for f in CURVES { assert!(f.len() >= 4); }
}
