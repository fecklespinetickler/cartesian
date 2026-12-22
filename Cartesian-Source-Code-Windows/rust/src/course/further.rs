//! Cartesian's course: A-level Further Maths, 9FM0 and 8FM0. Core Pure 1 and 2 for everyone, and eight
//! option modules of which a student takes two. Each section names the question types that practise it.
use super::{Book, Ch, Paper};

pub const BOOKS: &[Book] = &[
    Book { id: "cp1", name: "Core Pure Mathematics 1", short: "Core Pure 1", yr: "AS" }, Book { id: "cp2", name: "Core Pure Mathematics 2", short: "Core Pure 2", yr: "A2" },
    Book { id: "fp1", name: "Further Pure Mathematics 1", short: "Further Pure 1", yr: "OP" }, Book { id: "fp2", name: "Further Pure Mathematics 2", short: "Further Pure 2", yr: "OP" },
    Book { id: "fs1", name: "Further Statistics 1", short: "Further Stats 1", yr: "OP" }, Book { id: "fs2", name: "Further Statistics 2", short: "Further Stats 2", yr: "OP" },
    Book { id: "fm1", name: "Further Mechanics 1", short: "Further Mech 1", yr: "OP" }, Book { id: "fm2", name: "Further Mechanics 2", short: "Further Mech 2", yr: "OP" },
    Book { id: "d1", name: "Decision Mathematics 1", short: "Decision 1", yr: "OP" }, Book { id: "d2", name: "Decision Mathematics 2", short: "Decision 2", yr: "OP" }];
pub const STRANDS: &[(&str, &str)] = &[("core", "Core pure"), ("pure", "Further pure"), ("stats", "Further statistics"), ("mech", "Further mechanics"), ("decision", "Decision")];
/// Chapters in the AS course, 8FM0. Core Pure 1 is all AS.
const AS: &[&str] = &["fp1-1", "fp1-2", "fp1-4", "fp1-5", "fp1-8", "fp2-1", "fp2-2", "fp2-3", "fp2-4", "fp2-5", "fs1-1", "fs1-2", "fs1-4", "fs1-6", "fs2-1", "fs2-2", "fs2-3", "fm1-1", "fm1-2", "fm1-4", "fm2-1", "fm2-2", "fm2-4", "d1-1", "d1-2", "d1-3", "d1-4", "d1-6", "d1-8", "d2-2", "d2-3", "d2-6", "d2-7"];
/// Question types in those chapters that only the full A level asks for.
const LATER: &[&str] = &["x-line", "n-simp", "n-mid", "u-fer", "u-comb", "l-map", "f-hgeo", "j-two", "mi-vec", "ci-ver", "ki-x", "ne-flo", "gt-lp", "rr-two", "v8-sim", "x1-inv", "x1-cnt", "q1-ver", "q4-xv"];
pub fn later(t: &str) -> bool { LATER.contains(&t) }
pub fn year(c: &Ch) -> &'static str { if c.book().id == "cp1" || AS.contains(&c.id) { "AS" } else { "A2" } }
/// "Matrices (Core Pure, topic 3)"
pub fn spec(c: &Ch) -> String { let (n, t) = c.spec.split_once(' ').unwrap(); format!("{t} ({}, topic {n})", if c.s == "core" { "Core Pure" } else { c.book().name }) }

macro_rules! ch { ($id:literal, $n:literal, $s:literal, $w:literal, [$($p:literal),*], ($rk:literal, $r:literal), $spec:literal, [$($note:literal),* $(,)?], [$(($sec:literal, [$($t:literal),*])),* $(,)?]) => { Ch { id: $id, name: $n, s: $s, w: $w, pre: &[$($p),*], reward: ($rk, $r), spec: $spec, old: &[], notes: &[$($note),*], secs: &[$(($sec, &[$($t),*])),*] } } }
pub const CHAPTERS: &[Ch] = &[
// ================================================================ Core Pure Mathematics 1
ch!("cp1-1", "Complex numbers", "core", 2.0, [], ("mode", "clinic"), "2 Complex numbers", [
    r"$\mathrm{i}^2=-1$, so $\sqrt{-9}=3\mathrm{i}$. Add, subtract and multiply as you would brackets in algebra.",
    r"The conjugate of $z=a+b\mathrm{i}$ is $z^*=a-b\mathrm{i}$, and $zz^*=a^2+b^2$ is real. Divide by multiplying top and bottom by the conjugate.",
    r"If an equation has real coefficients, complex roots come in conjugate pairs.",
    r"A pair $p\pm q\mathrm{i}$ gives the real factor $z^2-2pz+(p^2+q^2)$."],
  [("Imaginary and complex numbers", ["c1-add", "m1-eq"]), ("Multiplying complex numbers", ["c1-mul", "m1-sq"]), ("Complex conjugation", ["c1-div", "c1-conj"]), ("Roots of quadratic equations", ["c1-quad", "c1-coef"]), ("Solving cubic and quartic equations", ["c1-cub", "c1-quar"])]),
ch!("cp1-2", "Argand diagrams", "core", 2.0, ["cp1-1"], ("curve", "rose"), "2 Complex numbers", [
    r"$|a+b\mathrm{i}|=\sqrt{a^2+b^2}$. The argument is the angle from the positive real axis, with $-\pi<\arg z\le\pi$. Always sketch the point first.",
    r"$z=r(\cos\theta+\mathrm{i}\sin\theta)$. Multiplying multiplies the moduli and adds the arguments; dividing divides and subtracts.",
    r"$|z-z_1|=r$ is a circle, $|z-z_1|=|z-z_2|$ is a perpendicular bisector, and $\arg(z-z_1)=\theta$ is a half-line from $z_1$.",
    r"Rewrite $|z+3-2\mathrm{i}|$ as $|z-(-3+2\mathrm{i})|$ before reading off the centre."],
  [("Argand diagrams", ["ar-mod"]), ("Modulus and argument", ["ar-mod"]), ("Modulus–argument form", ["ar-form", "ar-prod", "m2-pol"]), ("Loci in the Argand diagram", ["ar-circ", "ar-bis", "ar-ray", "m2-far"]), ("Regions in the Argand diagram", ["ar-area", "m2-reg"])]),
ch!("cp1-3", "Series", "core", 1.0, [], ("title", "Summation Station"), "4 Further algebra and functions", [
    r"$\sum_{r=1}^{n}1=n$ and $\sum_{r=1}^{n}r=\frac{1}{2}n(n+1)$.",
    r"$\sum_{r=1}^{n}r^2=\frac{1}{6}n(n+1)(2n+1)$ and $\sum_{r=1}^{n}r^3=\frac{1}{4}n^2(n+1)^2$.",
    r"To start later: $\sum_{r=k}^{n}=\sum_{r=1}^{n}-\sum_{r=1}^{k-1}$.",
    r"Factorise straight away. Take out $n(n+1)$ and the smallest fraction before expanding anything."],
  [("Sums of natural numbers", ["se-nat", "m3-rng"]), ("Sums of squares and cubes", ["se-sq", "se-cub", "se-hence", "m3-cub"])]),
ch!("cp1-4", "Roots of polynomials", "core", 1.5, ["cp1-1"], ("title", "Root Finder"), "4 Further algebra and functions", [
    r"Quadratic $ax^2+bx+c$: $\alpha+\beta=-\frac{b}{a}$, $\alpha\beta=\frac{c}{a}$.",
    r"Cubic: $\sum\alpha=-\frac{b}{a}$, $\sum\alpha\beta=\frac{c}{a}$, $\alpha\beta\gamma=-\frac{d}{a}$. The signs alternate, and a quartic carries on with $\alpha\beta\gamma\delta=\frac{e}{a}$.",
    r"$\sum\alpha^2=\left(\sum\alpha\right)^2-2\sum\alpha\beta$, whatever the degree.",
    r"For an equation with roots $k\alpha+m$, let $w=kx+m$, make $x$ the subject and substitute."],
  [("Roots of a quadratic equation", ["rt-quad", "m4-sq"]), ("Roots of a cubic equation", ["rt-cub"]), ("Roots of a quartic equation", ["rt-quart"]), ("Expressions relating to the roots", ["rt-cub", "rt-quart", "m4-cb"]), ("Linear transformations of roots", ["rt-new", "m4-rec"])]),
ch!("cp1-5", "Volumes of revolution", "core", 1.5, [], ("theme", "blueprint"), "5 Further calculus", [
    r"About the $x$-axis: $V=\pi\int_a^b y^2\,dx$. About the $y$-axis: $V=\pi\int_a^b x^2\,dy$, with $y$ limits.",
    r"Square $y$ before integrating: $(x^2+3)^2$ has a middle term.",
    r"For the region between two curves, subtract volumes: $\pi\int\left(y_1^2-y_2^2\right)dx$, not $\pi\int(y_1-y_2)^2dx$.",
    r"A cone, $\frac{1}{3}\pi r^2h$, or a cylinder, $\pi r^2h$, often saves an integral."],
  [("Volumes around the x-axis", ["vo-x", "m5-rt"]), ("Volumes around the y-axis", ["vo-y", "m5-y"]), ("Adding and subtracting volumes", ["vo-sub"]), ("Modelling with volumes of revolution", ["vo-mod"])]),
ch!("cp1-6", "Matrices", "core", 2.0, [], ("title", "Matrix Reloaded"), "3 Matrices", [
    r"Multiply rows by columns. $\mathbf{AB}$ exists only if the columns of $\mathbf{A}$ match the rows of $\mathbf{B}$, and usually $\mathbf{AB}\ne\mathbf{BA}$.",
    r"$\det\begin{pmatrix}a&b\\c&d\end{pmatrix}=ad-bc$. A matrix with determinant 0 is singular and has no inverse.",
    r"$\begin{pmatrix}a&b\\c&d\end{pmatrix}^{-1}=\frac{1}{ad-bc}\begin{pmatrix}d&-b\\-c&a\end{pmatrix}$. For 3 by 3: minors, signs, transpose, divide by the determinant.",
    r"$(\mathbf{AB})^{-1}=\mathbf{B}^{-1}\mathbf{A}^{-1}$.",
    r"Three planes: a unique point if the determinant is not 0. If it is 0, consistent equations give a line (a sheaf) and inconsistent ones a prism or parallel planes."],
  [("Introduction to matrices", ["ma-mul"]), ("Matrix multiplication", ["ma-mul"]), ("Determinants", ["ma-det", "m6-k"]), ("Inverting a 2 by 2 matrix", ["ma-inv", "m6-eqn"]), ("Inverting a 3 by 3 matrix", ["ma-inv3", "m6-adj"]), ("Solving systems of equations using matrices", ["ma-sys", "ma-geo"])]),
ch!("cp1-7", "Linear transformations", "core", 2.0, ["cp1-6"], ("mode", "sprint"), "3 Matrices", [
    r"The columns of a matrix are the images of $(1,0)$ and $(0,1)$. Draw them to recognise a transformation.",
    r"Rotation through $\theta$ anticlockwise about $O$: $\begin{pmatrix}\cos\theta&-\sin\theta\\\sin\theta&\cos\theta\end{pmatrix}$.",
    r"$\mathbf{PQ}$ means $\mathbf{Q}$ first, then $\mathbf{P}$.",
    r"The area scale factor is $|\det\mathbf{M}|$. A negative determinant means the shape is also reflected.",
    r"To undo a transformation, multiply on the left by the inverse."],
  [("Linear transformations in two dimensions", ["tr-name", "tr-inv"]), ("Reflections and rotations", ["tr-name", "tr-rot"]), ("Enlargements and stretches", ["tr-area", "tr-name"]), ("Successive transformations", ["tr-comp", "m7-seq"]), ("Linear transformations in three dimensions", ["tr-3d", "m7-pln"]), ("The inverse of a linear transformation", ["tr-back", "m7-pre"])]),
ch!("cp1-8", "Proof by induction", "core", 1.5, ["cp1-3", "cp1-6"], ("title", "Domino Theorist"), "1 Proof", [
    r"Four steps: basis ($n=1$), assumption ($n=k$), induction ($n=k+1$), conclusion.",
    r"Series: add the $(k+1)$th term to the assumed sum, then factorise towards the target.",
    r"Divisibility: write $f(k+1)$ in terms of $f(k)$ plus multiples of the divisor.",
    r"Matrices: $\mathbf{M}^{k+1}=\mathbf{M}^k\mathbf{M}$.",
    r"The conclusion earns a mark: if true for $n=k$ then true for $n=k+1$; true for $n=1$; so true for all positive integers $n$."],
  [("Proof by mathematical induction", ["in-ser", "m8-ser"]), ("Proving divisibility results", ["in-div", "m8-div"]), ("Proving statements involving matrices", ["in-mat", "m8-mat"])]),
ch!("cp1-9", "Vectors", "core", 2.0, [], ("curve", "spiral"), "6 Further vectors", [
    r"Line: $\mathbf{r}=\mathbf{a}+\lambda\mathbf{b}$, or $\frac{x-a_1}{b_1}=\frac{y-a_2}{b_2}=\frac{z-a_3}{b_3}$. Plane: $\mathbf{r}\cdot\mathbf{n}=\mathbf{a}\cdot\mathbf{n}$, or $n_1x+n_2y+n_3z=d$.",
    r"$\mathbf{a}\cdot\mathbf{b}=|\mathbf{a}||\mathbf{b}|\cos\theta$. Perpendicular vectors have $\mathbf{a}\cdot\mathbf{b}=0$.",
    r"Between a line and a plane, find the angle with the normal and subtract from 90°.",
    r"Skew lines are not parallel and do not meet: the third equation fails.",
    r"Distance from $(\alpha,\beta,\gamma)$ to $ax+by+cz+d=0$ is $\frac{|a\alpha+b\beta+c\gamma+d|}{\sqrt{a^2+b^2+c^2}}$."],
  [("Equation of a line in three dimensions", ["ve-line", "m9-on"]), ("Equation of a plane in three dimensions", ["ve-plane", "m9-pl"]), ("Scalar product", ["ve-ang"]), ("Calculating angles between lines and planes", ["ve-ang", "m9-prp"]), ("Points of intersection", ["ve-meet", "ve-int"]), ("Finding perpendiculars", ["ve-dpl", "ve-dln"])]),
// ================================================================ Core Pure Mathematics 2
ch!("cp2-1", "Complex numbers", "core", 2.0, ["cp1-2"], ("theme", "aurora"), "2 Complex numbers", [
    r"$e^{\mathrm{i}\theta}=\cos\theta+\mathrm{i}\sin\theta$, so $z=re^{\mathrm{i}\theta}$.",
    r"De Moivre: $\left(r(\cos\theta+\mathrm{i}\sin\theta)\right)^n=r^n(\cos n\theta+\mathrm{i}\sin n\theta)$.",
    r"If $z=e^{\mathrm{i}\theta}$ then $z^n+\frac{1}{z^n}=2\cos n\theta$ and $z^n-\frac{1}{z^n}=2\mathrm{i}\sin n\theta$.",
    r"To solve $z^n=w$, add $2k\pi$ to the argument of $w$ before dividing by $n$. The $n$ roots form a regular polygon.",
    r"Sum $C+\mathrm{i}S$ as a geometric series, then take real or imaginary parts."],
  [("Exponential form of complex numbers", ["d-exp"]), ("Multiplying and dividing complex numbers", ["d-exp", "n1-div"]), ("De Moivre’s theorem", ["d-dm", "n1-frc"]), ("Trigonometric identities", ["d-trig", "d-pow"]), ("Sums of series", ["d-sum"]), ("nth roots of a complex number", ["d-root", "n1-unt"]), ("Solving geometric problems", ["d-poly"])]),
ch!("cp2-2", "Series", "core", 1.5, ["cp1-3"], ("curve", "wave"), "4 Further algebra and functions", [
    r"Method of differences: if the term is $f(r)-f(r+1)$, the sum is $f(1)-f(n+1)$. Write out the first and last few terms to see what survives.",
    r"Maclaurin: $f(x)=f(0)+xf'(0)+\frac{x^2}{2!}f''(0)+\ldots+\frac{x^r}{r!}f^{(r)}(0)+\ldots$",
    r"$e^x$, $\sin x$ and $\cos x$ are valid for all $x$; $\ln(1+x)$ only for $-1<x\le1$.",
    r"For a compound function, substitute into a standard series and multiply out only as far as you need."],
  [("The method of differences", ["s-diff", "n2-inf"]), ("Higher derivatives", ["s-high"]), ("Maclaurin series", ["s-mac"]), ("Series expansions of compound functions", ["s-comp", "n2-prd"])]),
ch!("cp2-3", "Methods in calculus", "core", 1.5, [], ("title", "Improper Integrator"), "5 Further calculus", [
    r"Improper integral: replace the awkward limit by $t$, integrate, then let $t$ tend to it. It converges only if the limit exists.",
    r"Mean value of $f$ on $[a,b]$ is $\frac{1}{b-a}\int_a^bf(x)\,dx$.",
    r"$\frac{d}{dx}\arcsin x=\frac{1}{\sqrt{1-x^2}}$ and $\frac{d}{dx}\arctan x=\frac{1}{1+x^2}$.",
    r"$\int\frac{1}{\sqrt{a^2-x^2}}\,dx=\arcsin\frac{x}{a}+c$ and $\int\frac{1}{a^2+x^2}\,dx=\frac{1}{a}\arctan\frac{x}{a}+c$.",
    r"A factor $x^2+c$ in partial fractions needs $\frac{Bx+C}{x^2+c}$ on top."],
  [("Improper integrals", ["k-imp", "n3-inf"]), ("The mean value of a function", ["k-mean", "n3-mnf"]), ("Differentiating inverse trigonometric functions", ["k-dinv"]), ("Integrating with inverse trigonometric functions", ["k-iinv", "n3-sqr"]), ("Integrating using partial fractions", ["k-pf"])]),
ch!("cp2-4", "Volumes of revolution", "core", 1.5, ["cp1-5"], ("theme", "chalkboard"), "5 Further calculus", [
    r"The same two formulae as before, now with every integration method you know.",
    r"Parametric: $V=\pi\int y^2\frac{dx}{dt}\,dt$ about the $x$-axis and $\pi\int x^2\frac{dy}{dt}\,dt$ about the $y$-axis. Change the limits to $t$.",
    r"Useful: $\sin^2x=\frac{1}{2}(1-\cos2x)$, $\tan^2x=\sec^2x-1$."],
  [("Volumes of revolution around the x-axis", ["w-x", "n4-exp"]), ("Volumes of revolution around the y-axis", ["w-y", "n4-ln"]), ("Volumes of revolution of parametrically defined curves", ["w-par"]), ("Modelling with volumes of revolution", ["w-mod"])]),
ch!("cp2-5", "Polar coordinates", "core", 1.5, ["cp2-3"], ("curve", "cardioid"), "7 Polar coordinates", [
    r"$x=r\cos\theta$, $y=r\sin\theta$, $r^2=x^2+y^2$, $\tan\theta=\frac{y}{x}$.",
    r"$r=a$ is a circle, $\theta=\alpha$ a half-line, $r=a(1+\cos\theta)$ a cardioid. $r=a(p+q\cos\theta)$ is egg-shaped if $p\ge2q$ and dimpled if $q\le p<2q$.",
    r"Area $=\frac{1}{2}\int_\alpha^\beta r^2\,d\theta$.",
    r"Tangents parallel to the initial line: $\frac{d}{d\theta}(r\sin\theta)=0$. Perpendicular to it: $\frac{d}{d\theta}(r\cos\theta)=0$."],
  [("Polar coordinates and equations", ["po-cart", "n5-crv"]), ("Sketching curves", ["po-sk"]), ("Area enclosed by a polar curve", ["po-area", "n5-car"]), ("Tangents to polar curves", ["po-tan"])]),
ch!("cp2-6", "Hyperbolic functions", "core", 1.5, ["cp2-3"], ("curve", "damped"), "8 Hyperbolic functions", [
    r"$\sinh x=\frac{e^x-e^{-x}}{2}$, $\cosh x=\frac{e^x+e^{-x}}{2}$, $\tanh x=\frac{\sinh x}{\cosh x}$.",
    r"$\cosh^2x-\sinh^2x=1$. Osborn’s rule: take a trig identity and change the sign of any product of two sines.",
    r"$\operatorname{arsinh}x=\ln\left(x+\sqrt{x^2+1}\right)$, $\operatorname{arcosh}x=\ln\left(x+\sqrt{x^2-1}\right)$ for $x\ge1$.",
    r"$\frac{d}{dx}\sinh x=\cosh x$, $\frac{d}{dx}\cosh x=\sinh x$ (no minus sign), $\frac{d}{dx}\tanh x=\operatorname{sech}^2x$.",
    r"$\int\frac{1}{\sqrt{x^2+a^2}}\,dx=\operatorname{arsinh}\frac{x}{a}+c$, $\int\frac{1}{\sqrt{x^2-a^2}}\,dx=\operatorname{arcosh}\frac{x}{a}+c$."],
  [("Introduction to hyperbolic functions", ["h-def", "n6-giv"]), ("Inverse hyperbolic functions", ["h-inv", "n6-lnf"]), ("Identities and equations", ["h-eq", "n6-eqn"]), ("Differentiating hyperbolic functions", ["h-dif", "n6-min"]), ("Integrating hyperbolic functions", ["h-int", "n6-int"])]),
ch!("cp2-7", "Methods in differential equations", "core", 2.0, ["cp2-3"], ("mode", "gauntlet"), "9 Differential equations", [
    r"First order: for $\frac{dy}{dx}+P(x)y=Q(x)$ multiply by $e^{\int P\,dx}$. The left side becomes the derivative of $ye^{\int P\,dx}$.",
    r"Second order: solve the auxiliary equation $am^2+bm+c=0$. Two real roots: $Ae^{\alpha x}+Be^{\beta x}$. Repeated: $(A+Bx)e^{\alpha x}$. Complex $p\pm q\mathrm{i}$: $e^{px}(A\cos qx+B\sin qx)$.",
    r"General solution = complementary function + particular integral.",
    r"If the trial particular integral is already in the complementary function, multiply it by $x$.",
    r"Apply boundary conditions last, to the full general solution."],
  [("First-order differential equations", ["e-int", "n7-if"]), ("Second-order homogeneous differential equations", ["e-hom", "n7-typ"]), ("Second-order non-homogeneous differential equations", ["e-part", "n7-pi"]), ("Using boundary conditions", ["e-bc"])]),
ch!("cp2-8", "Modelling with differential equations", "core", 1.5, ["cp2-7"], ("theme", "night"), "9 Differential equations", [
    r"Rate of change = rate in − rate out. In a mixing problem, the rate out is the concentration times the flow.",
    r"Simple harmonic motion: $\ddot x=-\omega^2x$, $x=a\sin(\omega t+\alpha)$, $v^2=\omega^2(a^2-x^2)$, period $\frac{2\pi}{\omega}$.",
    r"Damped: $\ddot x+k\dot x+\omega^2x=0$ is heavily damped if $k^2>4\omega^2$, critically if equal, lightly if less.",
    r"Coupled equations: differentiate one, then substitute from both to get a second-order equation in one variable."],
  [("Modelling with first-order differential equations", ["q-mix", "n8-vel"]), ("Simple harmonic motion", ["q-shm", "n8-shm"]), ("Damped and forced harmonic motion", ["q-damp", "n8-dmp"]), ("Coupled first-order simultaneous differential equations", ["q-coup", "n8-cpl"])]),
// ================================================================ Further Pure Mathematics 1
ch!("fp1-1", "Vectors", "pure", 1.5, ["cp1-9"], ("title", "Cross Producer"), "5 Further vectors", [
    r"$\mathbf{a}\times\mathbf{b}$ is perpendicular to both, with size $|\mathbf{a}||\mathbf{b}|\sin\theta$, and $\mathbf{b}\times\mathbf{a}=-\mathbf{a}\times\mathbf{b}$.",
    r"Triangle area $\frac{1}{2}|\mathbf{a}\times\mathbf{b}|$, parallelogram $|\mathbf{a}\times\mathbf{b}|$.",
    r"Parallelepiped $|\mathbf{a}\cdot(\mathbf{b}\times\mathbf{c})|$, tetrahedron one sixth of that.",
    r"Line: $(\mathbf{r}-\mathbf{a})\times\mathbf{b}=\mathbf{0}$."],
  [("Vector product", ["x-cross"]), ("Finding areas", ["x-area"]), ("Scalar triple product", ["x-vol", "v1-k"]), ("Straight lines", ["x-line"]), ("Solving geometrical problems", ["x-vol", "x-area"])]),
ch!("fp1-2", "Conic sections 1", "pure", 1.5, [], ("title", "Focus Finder"), "4 Coordinate systems", [
    r"Parabola $y^2=4ax$: focus $(a,0)$, directrix $x=-a$, general point $(at^2,2at)$.",
    r"Rectangular hyperbola $xy=c^2$: general point $\left(ct,\frac{c}{t}\right)$.",
    r"Every point of a parabola is as far from the focus as from the directrix.",
    r"Tangent to $y^2=4ax$ at $t$: $ty=x+at^2$. Tangent to $xy=c^2$ at $t$: $x+t^2y=2ct$."],
  [("Parametric equations", ["y-par"]), ("Parabolas", ["y-par"]), ("Rectangular hyperbolas", ["y-rec", "v2-rec"]), ("Tangents and normals", ["y-tan"]), ("Loci", ["y-loc"])]),
ch!("fp1-3", "Conic sections 2", "pure", 1.5, ["fp1-2"], ("title", "Eccentric"), "4 Coordinate systems", [
    r"Ellipse $\frac{x^2}{a^2}+\frac{y^2}{b^2}=1$: $b^2=a^2(1-e^2)$, foci $(\pm ae,0)$, directrices $x=\pm\frac{a}{e}$.",
    r"Hyperbola $\frac{x^2}{a^2}-\frac{y^2}{b^2}=1$: $b^2=a^2(e^2-1)$, the same foci and directrices, asymptotes $y=\pm\frac{b}{a}x$.",
    r"Parametrise with $(a\cos\theta,b\sin\theta)$ and $(a\sec\theta,b\tan\theta)$ or $(a\cosh t,b\sinh t)$."],
  [("Ellipses", ["z-ell"]), ("Hyperbolas", ["z-hyp", "v3-foc"]), ("Eccentricity", ["z-ell", "z-hyp"]), ("Tangents and normals to an ellipse", ["z-tan"]), ("Tangents and normals to a hyperbola", ["z-thy"]), ("Loci", ["z-tan", "z-thy"])]),
ch!("fp1-4", "Inequalities", "pure", 1.0, [], ("title", "Greater Than"), "7 Inequalities", [
    r"Never multiply an inequality by something that could be negative. Multiply by its square, or collect everything on one side.",
    r"Find the critical values, including those that make a denominator zero, then test each interval.",
    r"Values that make a denominator zero are never included.",
    r"With a modulus, sketch both sides and find where they cross."],
  [("Algebraic methods", ["i-frac", "v4-quo"]), ("Using graphs to solve inequalities", ["i-two"]), ("Modulus inequalities", ["i-mod"])]),
ch!("fp1-5", "The t-formulae", "pure", 1.0, [], ("title", "Half-Angled"), "1 Further trigonometry", [
    r"With $t=\tan\frac{\theta}{2}$: $\sin\theta=\frac{2t}{1+t^2}$, $\cos\theta=\frac{1-t^2}{1+t^2}$, $\tan\theta=\frac{2t}{1-t^2}$.",
    r"They turn $a\cos\theta+b\sin\theta=c$ into a quadratic in $t$.",
    r"Check $\theta=\pi$ separately: $\tan\frac{\theta}{2}$ does not exist there."],
  [("The t-formulae", ["t-val", "v5-tfm"]), ("Applying the t-formulae to trigonometric identities", ["t-id"]), ("Solving trigonometric equations", ["t-eq"]), ("Modelling with trigonometry", ["t-eq"])]),
ch!("fp1-6", "Taylor series", "pure", 1.0, ["cp2-2"], ("title", "Swift Expander"), "2 Further calculus", [
    r"$f(x)=f(a)+(x-a)f'(a)+\frac{(x-a)^2}{2!}f''(a)+\ldots$ Maclaurin is the case $a=0$.",
    r"To find a limit, replace each function by its series and cancel.",
    r"For a differential equation, differentiate it repeatedly and put in the starting values to get each derivative."],
  [("Taylor series", ["ta-ser", "v6-tay"]), ("Finding limits", ["ta-lim"]), ("Series solutions of differential equations", ["ta-de"])]),
ch!("fp1-7", "Methods in calculus", "pure", 1.0, ["fp1-5"], ("title", "Off to l’Hospital"), "2 Further calculus", [
    r"Leibnitz: $\frac{d^n}{dx^n}(uv)=\sum\binom{n}{r}\frac{d^ru}{dx^r}\frac{d^{n-r}v}{dx^{n-r}}$, like the binomial expansion.",
    r"L’Hospital: if top and bottom both tend to 0, or both to infinity, differentiate each separately and try again.",
    r"Weierstrass: $t=\tan\frac{x}{2}$ gives $dx=\frac{2}{1+t^2}\,dt$."],
  [("Leibnitz’s theorem and nth derivatives", ["m-leib"]), ("L’Hospital’s rule", ["m-hop", "v7-lhp"]), ("The Weierstrass substitution", ["m-wei"])]),
ch!("fp1-8", "Numerical methods", "pure", 1.0, [], ("title", "Step by Step"), "6 Further numerical methods", [
    r"Euler: $y_{n+1}\approx y_n+hf(x_n,y_n)$.",
    r"Midpoint: $y_{n+1}\approx y_{n-1}+2hf(x_n,y_n)$. You need two starting values.",
    r"Second order: $\left(\frac{d^2y}{dx^2}\right)_n\approx\frac{y_{n+1}-2y_n+y_{n-1}}{h^2}$.",
    r"Simpson: $\frac{h}{3}\left(\text{ends}+4\times\text{odds}+2\times\text{evens}\right)$, with an even number of strips."],
  [("Solving first-order differential equations", ["n-eul", "n-mid"]), ("Solving second-order differential equations", ["n-sec"]), ("Simpson’s rule", ["n-simp", "v8-sim"])]),
ch!("fp1-9", "Reducible differential equations", "pure", 1.0, ["cp2-7"], ("title", "Great Substitute"), "3 Further differential equations", [
    r"With $y=vx$, use $\frac{dy}{dx}=v+x\frac{dv}{dx}$. With $z=y^{k}$, differentiate and replace every $y$.",
    r"With $x=e^u$: $x\frac{dy}{dx}=\frac{dy}{du}$ and $x^2\frac{d^2y}{dx^2}=\frac{d^2y}{du^2}-\frac{dy}{du}$.",
    r"Always turn the answer back into the original variables."],
  [("First-order differential equations", ["r-one", "v9-vy"]), ("Second-order differential equations", ["r-two"]), ("Modelling with differential equations", ["r-one", "r-two"])]),
// ================================================================ Further Pure Mathematics 2
ch!("fp2-1", "Number theory", "pure", 1.5, [], ("title", "Prime Suspect"), "5 Number theory", [
    r"Euclid: divide, then divide the divisor by the remainder, until the remainder is 0. The last non-zero remainder is the highest common factor.",
    r"Bézout: work back up to write $\gcd(a,b)=ax+by$.",
    r"$a\equiv b\pmod n$ means $n$ divides $a-b$. Add, multiply and take powers freely, but divide only by numbers coprime to $n$.",
    r"Fermat: if $p$ is prime and does not divide $a$, then $a^{p-1}\equiv1\pmod p$.",
    r"Arrangements ${}^nP_r=\frac{n!}{(n-r)!}$; choices $\binom{n}{r}$."],
  [("The division algorithm", ["u-euc"]), ("The Euclidean algorithm", ["u-euc"]), ("Modular arithmetic", ["u-mod"]), ("Divisibility tests", ["u-dig"]), ("Solving congruence equations", ["u-cong"]), ("Fermat’s little theorem", ["u-fer", "x1-inv"]), ("Combinatorics", ["u-comb", "x1-cnt"])]),
ch!("fp2-2", "Groups", "pure", 1.5, ["fp2-1"], ("title", "Group Leader"), "1 Groups", [
    r"A group needs closure, associativity, an identity and an inverse for every element.",
    r"In a Cayley table every element appears exactly once in each row and column.",
    r"The order of an element is the smallest power that gives the identity.",
    r"Lagrange: the order of a subgroup divides the order of the group.",
    r"Isomorphic groups have matching orders of elements."],
  [("The axioms for a group", ["g-ax"]), ("Cayley tables and finite groups", ["g-cay", "x2-zn"]), ("Order and subgroups", ["g-ord", "g-sub"]), ("Isomorphism", ["g-iso"])]),
ch!("fp2-3", "Complex numbers", "pure", 1.0, ["cp1-2"], ("title", "Circle of Apollonius"), "4 Further complex numbers", [
    r"$|z-a|=k|z-b|$ with $k\ne1$ is a circle. Put $z=x+\mathrm{i}y$ and square.",
    r"$\arg\left(\frac{z-a}{z-b}\right)=\theta$ is an arc of a circle with ends $a$ and $b$.",
    r"For a transformation $w=f(z)$, make $z$ the subject, then use what you know about $z$."],
  [("Loci in an Argand diagram", ["l-apo", "x3-apo"]), ("Further loci in an Argand diagram", ["l-arc"]), ("Regions in an Argand diagram", ["l-arc", "l-apo"]), ("Further regions in an Argand diagram", ["l-apo"]), ("Transformations of the complex plane", ["l-map"])]),
ch!("fp2-4", "Recurrence relations", "pure", 1.0, [], ("title", "Déjà Vu"), "6 Further sequences and series", [
    r"First order $u_{n+1}=au_n+b$: the complementary function is $ca^n$, plus a particular solution.",
    r"Second order: solve $r^2-ar-b=0$. Distinct roots: $A\alpha^n+B\beta^n$. Repeated: $(A+Bn)\alpha^n$.",
    r"Find the constants last, from the first one or two terms.",
    r"Induction on a second-order recurrence needs two base cases and two assumptions."],
  [("Forming recurrence relations", ["j-form"]), ("Solving first-order recurrence relations", ["j-one", "x4-one"]), ("Solving second-order recurrence relations", ["j-two"]), ("Proving closed forms", ["j-ind"])]),
ch!("fp2-5", "Matrix algebra", "pure", 1.5, ["cp1-7"], ("title", "Eigen Valued"), "3 Further matrix algebra", [
    r"Eigenvalues solve $\det(\mathbf{A}-\lambda\mathbf{I})=0$. Then solve $(\mathbf{A}-\lambda\mathbf{I})\mathbf{v}=\mathbf{0}$ for each eigenvector.",
    r"The eigenvalues add up to the trace and multiply to the determinant.",
    r"With eigenvectors as the columns of $\mathbf{P}$, $\mathbf{P}^{-1}\mathbf{AP}=\mathbf{D}$. For a symmetric matrix use unit vectors, and $\mathbf{P}^{-1}=\mathbf{P}^T$.",
    r"Cayley–Hamilton: a matrix satisfies its own characteristic equation."],
  [("Eigenvalues and eigenvectors", ["a-eig", "a-eig3"]), ("Reducing matrices to diagonal form", ["a-diag", "x5-dia"]), ("The Cayley–Hamilton theorem", ["a-cay"])]),
ch!("fp2-6", "Integration techniques", "pure", 1.0, ["cp2-6"], ("title", "Reduction Agent"), "2 Further calculus", [
    r"Reduction formula: integrate by parts to write $I_n$ in terms of $I_{n-1}$ or $I_{n-2}$.",
    r"Arc length: $\int\sqrt{1+\left(\frac{dy}{dx}\right)^2}\,dx$, or $\int\sqrt{\dot x^2+\dot y^2}\,dt$.",
    r"Surface area about the $x$-axis: $2\pi\int y\,ds$, with the same $ds$."],
  [("Reduction formulae", ["b-red", "x6-red"]), ("Arc length", ["b-arc", "x6-arc"]), ("Area of a surface of revolution", ["b-sur"])]),
// ================================================================ Further Statistics 1
ch!("fs1-1", "Discrete random variables", "stats", 1.0, [], ("title", "Great Expectations"), "1 Discrete probability distributions", [
    r"$E(X)=\sum xP(X=x)$ and $\operatorname{Var}(X)=E(X^2)-\left(E(X)\right)^2$.",
    r"$E(aX+b)=aE(X)+b$, but $\operatorname{Var}(aX+b)=a^2\operatorname{Var}(X)$.",
    r"$E(g(X))=\sum g(x)P(X=x)$.",
    r"Unknown probabilities: one equation from the total of 1, another from the mean or variance."],
  [("Expected value of a discrete random variable", ["f-ev"]), ("Variance of a discrete random variable", ["f-ev", "y1-ev"]), ("Expected value and variance of a function of X", ["f-cod"]), ("Solving problems involving random variables", ["f-sol"])]),
ch!("fs1-2", "Poisson distributions", "stats", 1.5, ["fs1-1"], ("title", "Something Fishy"), "2 Poisson and binomial distributions", [
    r"$P(X=x)=\frac{e^{-\lambda}\lambda^x}{x!}$. Events occur singly, independently, at a constant average rate.",
    r"Scale $\lambda$ to the interval in the question. Independent Poissons add: $\operatorname{Po}(\lambda)+\operatorname{Po}(\mu)=\operatorname{Po}(\lambda+\mu)$.",
    r"Mean and variance are both $\lambda$. Compare them to judge whether the model fits.",
    r"$B(n,p)\approx\operatorname{Po}(np)$ when $n$ is large and $p$ is small."],
  [("The Poisson distribution", ["f-poi", "y2-two"]), ("Modelling with the Poisson distribution", ["f-pmod"]), ("Adding Poisson distributions", ["f-padd"]), ("Mean and variance of a Poisson distribution", ["f-pmod"]), ("Mean and variance of the binomial distribution", ["f-bmv"]), ("Using the Poisson distribution to approximate the binomial", ["f-papp"])]),
ch!("fs1-3", "Geometric and negative binomial distributions", "stats", 1.0, ["fs1-1"], ("title", "First Success"), "3 Geometric and negative binomial distributions", [
    r"Geometric, trials up to the first success: $P(X=x)=p(1-p)^{x-1}$ and $P(X>x)=(1-p)^x$.",
    r"Mean $\frac{1}{p}$, variance $\frac{1-p}{p^2}$.",
    r"Negative binomial, trials up to the $r$th success: $P(X=x)=\binom{x-1}{r-1}p^r(1-p)^{x-r}$, mean $\frac{r}{p}$, variance $\frac{r(1-p)}{p^2}$."],
  [("The geometric distribution", ["f-geo"]), ("Mean and variance of a geometric distribution", ["f-gmv"]), ("The negative binomial distribution", ["f-nb", "y3-wai"]), ("Mean and variance of the negative binomial distribution", ["f-nbm"])]),
ch!("fs1-4", "Hypothesis testing", "stats", 1.0, ["fs1-2"], ("title", "Significant Other"), "4 Hypothesis testing", [
    r"State hypotheses in terms of $\lambda$ or $p$, scaled to the interval in the test.",
    r"One tail: find the probability of a result at least as extreme. Two tails: compare with half the significance level.",
    r"For a geometric test, a large $X$ is evidence that $p$ is small.",
    r"Finish in context, without claiming certainty."],
  [("Testing for the mean of a Poisson distribution", ["f-hpo", "y4-poi"]), ("Finding critical regions for a Poisson distribution", ["f-hcr"]), ("Hypothesis testing for the parameter p of a geometric distribution", ["f-hgeo"]), ("Finding critical regions for a geometric distribution", ["f-hgeo"])]),
ch!("fs1-5", "Central limit theorem", "stats", 1.0, ["fs1-2"], ("title", "Pulled to the Centre"), "5 Central limit theorem", [
    r"For a large sample from any distribution, $\bar X$ is approximately $N\left(\mu,\frac{\sigma^2}{n}\right)$.",
    r"Find $\mu$ and $\sigma^2$ from the original distribution first.",
    r"No continuity correction is needed for a sample mean at this level."],
  [("The central limit theorem", ["f-clt", "y5-clt"]), ("Applying the central limit theorem to other distributions", ["f-clx"])]),
ch!("fs1-6", "Chi-squared tests", "stats", 1.5, ["fs1-2"], ("title", "Goodness Fits"), "6 Chi-squared tests", [
    r"$X^2=\sum\frac{(O_i-E_i)^2}{E_i}$. Combine cells until every expected value is at least 5.",
    r"Degrees of freedom: cells − 1, minus one more for each parameter estimated from the data.",
    r"Contingency table: $E=\frac{\text{row total}\times\text{column total}}{\text{grand total}}$ and $(r-1)(c-1)$ degrees of freedom.",
    r"Reject $H_0$ (that the model fits, or that there is no association) when $X^2$ is above the critical value."],
  [("Goodness of fit", ["f-chi"]), ("Degrees of freedom and the chi-squared family of distributions", ["f-dof", "y6-dof"]), ("Testing a hypothesis", ["f-chi"]), ("Testing the goodness of fit with discrete data", ["f-fit"]), ("Using contingency tables", ["f-con"]), ("Applying goodness-of-fit tests to geometric distributions", ["f-fit"])]),
ch!("fs1-7", "Probability generating functions", "stats", 1.0, ["fs1-3"], ("title", "Generator"), "7 Probability generating functions", [
    r"$G_X(t)=E(t^X)=\sum P(X=x)t^x$, and $G_X(1)=1$.",
    r"$E(X)=G'(1)$ and $\operatorname{Var}(X)=G''(1)+G'(1)-\left(G'(1)\right)^2$.",
    r"For independent $X$ and $Y$: $G_{X+Y}(t)=G_X(t)G_Y(t)$. For $aX+b$: $t^bG_X(t^a)$.",
    r"Standard results: binomial $(1-p+pt)^n$, Poisson $e^{\lambda(t-1)}$, geometric $\frac{pt}{1-(1-p)t}$."],
  [("Probability generating functions", ["f-pgf"]), ("Probability generating functions of standard distributions", ["f-pgs"]), ("Mean and variance of a distribution", ["f-pgm", "y7-pgf"]), ("Sums of independent random variables", ["f-pgs"])]),
ch!("fs1-8", "Quality of tests", "stats", 1.0, ["fs1-4"], ("title", "Power User"), "8 Quality of tests", [
    r"Type I error: rejecting a true $H_0$. Its probability is the size of the test.",
    r"Type II error: not rejecting a false $H_0$.",
    r"Power $=1-P(\text{Type II error})$: the chance of rejecting $H_0$ when it is false."],
  [("Type I and Type II errors", ["f-err"]), ("Finding Type I and Type II errors using the normal distribution", ["f-nor"]), ("Calculate the size and power of a test", ["f-err", "y8-err"]), ("The power function", ["f-pow"])]),
// ================================================================ Further Statistics 2
ch!("fs2-1", "Linear regression", "stats", 1.0, [], ("title", "Line of Best Wit"), "1 Linear regression", [
    r"$S_{xy}=\sum xy-\frac{\sum x\sum y}{n}$, $S_{xx}=\sum x^2-\frac{(\sum x)^2}{n}$.",
    r"$y=a+bx$ with $b=\frac{S_{xy}}{S_{xx}}$ and $a=\bar y-b\bar x$.",
    r"Residual = observed − predicted, and $\text{RSS}=S_{yy}-\frac{(S_{xy})^2}{S_{xx}}$.",
    r"A pattern in the residuals suggests that a straight line is not a suitable model."],
  [("Least squares linear regression", ["o-reg"]), ("Residuals", ["o-res", "w1-rss"])]),
ch!("fs2-2", "Correlation", "stats", 1.0, ["fs2-1"], ("title", "Rank Outsider"), "3 Correlation", [
    r"$r=\frac{S_{xy}}{\sqrt{S_{xx}S_{yy}}}$. Coding does not change it.",
    r"Spearman: rank both sets, then $r_s=1-\frac{6\sum d^2}{n(n^2-1)}$.",
    r"Use Spearman when the data are ranks, or not linear, or not from a bivariate normal distribution.",
    r"Test $\rho=0$ by comparing with the critical value from the tables."],
  [("The product moment correlation coefficient", ["o-pmc"]), ("Spearman’s rank correlation coefficient", ["o-spe", "w2-spr"]), ("Hypothesis testing for zero correlation", ["o-hyp"])]),
ch!("fs2-3", "Continuous distributions", "stats", 1.5, [], ("title", "Continuously Cool"), "2 Continuous probability distributions", [
    r"$P(a<X<b)=\int_a^bf(x)\,dx$, the total area is 1, and $F(x)=\int_{-\infty}^xf(t)\,dt$.",
    r"$f(x)=\frac{d}{dx}F(x)$.",
    r"$E(X)=\int xf(x)\,dx$, $E(X^2)=\int x^2f(x)\,dx$. The median solves $F(m)=0.5$.",
    r"Uniform on $[a,b]$: mean $\frac{a+b}{2}$, variance $\frac{(b-a)^2}{12}$."],
  [("Continuous random variables", ["o-pdf"]), ("The cumulative distribution function", ["o-cdf"]), ("Mean and variance of a continuous distribution", ["o-mean", "w3-pdf"]), ("Mode, median, percentiles and skewness", ["o-med"]), ("The continuous uniform distribution", ["o-uni"]), ("Modelling with the continuous uniform distribution", ["o-uni"])]),
ch!("fs2-4", "Combinations of random variables", "stats", 1.0, [], ("title", "Sum Body"), "4 Combinations of random variables", [
    r"For independent normals, $aX\pm bY\sim N\left(a\mu_X\pm b\mu_Y,\ a^2\sigma_X^2+b^2\sigma_Y^2\right)$. Variances always add.",
    r"$X_1+X_2+X_3$ has variance $3\sigma^2$; $3X$ has variance $9\sigma^2$."],
  [("Combinations of random variables", ["o-com", "o-sum", "w4-com"])]),
ch!("fs2-5", "Estimation, confidence intervals and tests using a normal distribution", "stats", 1.5, ["fs2-4"], ("title", "Quietly Confident"), "5 Estimation, confidence intervals and tests", [
    r"Unbiased estimates: $\hat\mu=\bar x$ and $s^2=\frac{1}{n-1}\left(\sum x^2-n\bar x^2\right)$.",
    r"95% interval with known variance: $\bar x\pm1.96\frac{\sigma}{\sqrt n}$.",
    r"Difference of means: $z=\frac{(\bar x-\bar y)-(\mu_x-\mu_y)}{\sqrt{\frac{\sigma_x^2}{n_x}+\frac{\sigma_y^2}{n_y}}}$."],
  [("Estimators, bias and standard error", ["o-est"]), ("Confidence intervals", ["o-ci", "w5-ci"]), ("Hypothesis testing for the difference between means", ["o-dif"]), ("Use of large sample results for an unknown population", ["o-dif"])]),
ch!("fs2-6", "Further hypothesis tests", "stats", 1.0, ["fs2-5"], ("title", "F Grade"), "6 Other hypothesis tests and confidence intervals", [
    r"$\frac{(n-1)S^2}{\sigma^2}\sim\chi^2_{n-1}$ gives intervals and tests for a variance.",
    r"$\frac{S_1^2}{S_2^2}\sim F_{n_1-1,\,n_2-1}$ compares two variances. Put the larger estimate on top."],
  [("Variance of a normal distribution", ["o-vci"]), ("Hypothesis testing for the variance of a normal distribution", ["o-vte"]), ("The F-distribution", ["o-fte"]), ("The F-test", ["o-fte"])]),
ch!("fs2-7", "Confidence intervals and tests using the t-distribution", "stats", 1.0, ["fs2-5"], ("title", "Student of Student"), "7 Confidence intervals and tests using the t-distribution", [
    r"Small normal sample, variance unknown: $\frac{\bar X-\mu}{S/\sqrt n}\sim t_{n-1}$.",
    r"Paired data: work with the differences as one sample.",
    r"Two samples with equal variances: pool them, $s_p^2=\frac{(n_x-1)s_x^2+(n_y-1)s_y^2}{n_x+n_y-2}$."],
  [("Mean of a normal distribution with unknown variance", ["o-tci"]), ("Hypothesis test for the mean of a normal distribution with unknown variance", ["o-tci", "w7-tst"]), ("The paired t-test", ["o-tpa"]), ("Difference between means of two independent normal distributions", ["o-tpo"])]),
// ================================================================ Further Mechanics 1
ch!("fm1-1", "Momentum and impulse", "mech", 1.0, [], ("title", "Impulsive"), "1 Momentum and impulse", [
    r"Momentum $=mv$. Impulse $=Ft=mv-mu$, the change in momentum, in N s.",
    r"In a collision total momentum is conserved: $m_1u_1+m_2u_2=m_1v_1+m_2v_2$.",
    r"Choose a positive direction and give every velocity a sign.",
    r"As vectors: $\mathbf{I}=m\mathbf{v}-m\mathbf{u}$."],
  [("Momentum in one direction", ["mi-imp"]), ("Conservation of momentum", ["mi-con", "z1-two"]), ("Momentum as a vector", ["mi-vec"])]),
ch!("fm1-2", "Work, energy and power", "mech", 1.5, ["fm1-1"], ("title", "Powerhouse"), "2 Work, energy and power", [
    r"Work $=Fs$ along the line of motion. $\text{KE}=\frac{1}{2}mv^2$, $\text{PE}=mgh$.",
    r"With only gravity doing work, $\text{KE}+\text{PE}$ stays constant. Otherwise, work done against resistance = energy lost.",
    r"Power $=Fv$, where $F$ is the driving force. At maximum speed the forces balance."],
  [("Work done", ["we-wrk"]), ("Kinetic and potential energy", ["we-con"]), ("Conservation of mechanical energy and the work–energy principle", ["we-con", "z2-wrk"]), ("Power", ["we-pow"])]),
ch!("fm1-3", "Elastic strings and springs", "mech", 1.0, ["fm1-2"], ("title", "Highly Strung"), "3 Elastic strings and springs and elastic energy", [
    r"Hooke’s law: $T=\frac{\lambda x}{l}$, with natural length $l$ and extension $x$.",
    r"Elastic potential energy $=\frac{\lambda x^2}{2l}$.",
    r"A string goes slack; a spring can also push."],
  [("Hooke’s law and equilibrium problems", ["el-eq"]), ("Hooke’s law and dynamics problems", ["el-dyn"]), ("Elastic energy", ["el-en"]), ("Problems involving elastic energy", ["el-en", "z3-osc"])]),
ch!("fm1-4", "Elastic collisions in one dimension", "mech", 1.0, ["fm1-1"], ("title", "Newton’s Cradle"), "4 Elastic collisions in one dimension", [
    r"Newton’s law of restitution: $e=\frac{\text{speed of separation}}{\text{speed of approach}}$, with $0\le e\le1$.",
    r"Use it with conservation of momentum to find both final velocities.",
    r"Off a wall, the speed after is $e$ times the speed before.",
    r"Kinetic energy is conserved only if $e=1$."],
  [("Direct impact and Newton’s law of restitution", ["co-dir"]), ("Direct collision with a smooth plane", ["co-wal", "z4-wal"]), ("Loss of kinetic energy", ["co-dir"]), ("Successive direct impacts", ["co-suc"])]),
ch!("fm1-5", "Elastic collisions in two dimensions", "mech", 1.0, ["fm1-4"], ("title", "Snooker Loopy"), "5 Elastic collisions in two dimensions", [
    r"Split velocities along and perpendicular to the line of centres, or parallel and perpendicular to the wall.",
    r"Parallel to a smooth wall nothing changes; perpendicular to it, multiply by $e$ and reverse.",
    r"For two spheres, components perpendicular to the line of centres do not change. Along it, use momentum and restitution."],
  [("Oblique impact with a fixed surface", ["ob-wal", "z5-obl"]), ("Successive oblique impacts", ["ob-wal"]), ("Oblique impact of smooth spheres", ["ob-sph"])]),
// ================================================================ Further Mechanics 2
ch!("fm2-1", "Circular motion", "mech", 1.5, [], ("title", "Centripetal Force"), "1 Motion in a circle", [
    r"$v=r\omega$, and the acceleration towards the centre is $r\omega^2=\frac{v^2}{r}$.",
    r"Resolve vertically for equilibrium and towards the centre for $F=ma$.",
    r"In a vertical circle use energy for the speed, and $F=ma$ along the radius for the tension or reaction.",
    r"On a string, complete circles need $T\ge0$ at the top. On a rod, only $v\ge0$."],
  [("Angular speed", ["ci-ang"]), ("Acceleration of an object moving on a horizontal circular path", ["ci-ang", "q1-dsk"]), ("Three-dimensional problems with objects moving in horizontal circles", ["ci-con"]), ("Objects moving in vertical circles", ["ci-ver", "q1-ver"]), ("Objects not constrained on a circular path", ["ci-ver"])]),
ch!("fm2-2", "Centres of mass of plane figures", "mech", 1.5, [], ("title", "Well Balanced"), "2 Centres of mass of plane figures", [
    r"$\bar x=\frac{\sum m_ix_i}{\sum m_i}$ and $\bar y=\frac{\sum m_iy_i}{\sum m_i}$.",
    r"For a uniform lamina use areas as masses; for a framework use lengths. Subtract for holes.",
    r"A triangle’s centre of mass is the mean of its vertices.",
    r"Hung freely, a body rests with its centre of mass vertically below the point of suspension."],
  [("Centre of mass of a set of particles on a straight line", ["cm-par"]), ("Centre of mass of a set of particles arranged in a plane", ["cm-par"]), ("Centres of mass of standard uniform plane laminas", ["cm-lam"]), ("Centre of mass of a composite lamina", ["cm-lam"]), ("Centre of mass of a framework", ["cm-fra"]), ("Lamina in equilibrium", ["cm-til", "q2-lsh"]), ("Non-uniform composite laminas and frameworks", ["cm-fra"])]),
ch!("fm2-3", "Further centres of mass", "mech", 1.0, ["fm2-2"], ("title", "Topple Scorer"), "3 Further centres of mass", [
    r"Region under a curve: $\bar x=\frac{\int xy\,dx}{\int y\,dx}$, $\bar y=\frac{\int\frac{1}{2}y^2\,dx}{\int y\,dx}$.",
    r"Solid of revolution about the $x$-axis: $\bar x=\frac{\int xy^2\,dx}{\int y^2\,dx}$.",
    r"Solid cone $\frac{1}{4}h$ from the base, solid hemisphere $\frac{3}{8}r$ from the flat face.",
    r"A body topples when the vertical through its centre of mass passes outside its base. Compare with $\tan\alpha=\mu$ for sliding."],
  [("Using calculus to find centres of mass", ["fc-int", "q3-cal"]), ("Centre of mass of a uniform body", ["fc-sol"]), ("Non-uniform bodies", ["fc-sol"]), ("Rigid bodies in equilibrium", ["fc-top"]), ("Toppling and sliding", ["fc-top"])]),
ch!("fm2-4", "Kinematics", "mech", 1.0, [], ("title", "Change of Pace"), "5 Further kinematics", [
    r"Acceleration depends on $t$: integrate $a=\frac{dv}{dt}$.",
    r"Acceleration depends on $x$: use $a=v\frac{dv}{dx}=\frac{d}{dx}\left(\frac{1}{2}v^2\right)$.",
    r"Acceleration depends on $v$: separate variables, with $\frac{dv}{dt}$ for times or $v\frac{dv}{dx}$ for distances."],
  [("Acceleration varying with time", ["ki-t"]), ("Acceleration varying with displacement", ["ki-x"]), ("Acceleration varying with velocity", ["ki-v", "q4-xv"])]),
ch!("fm2-5", "Dynamics", "mech", 1.0, ["fm2-4"], ("title", "Simply Harmonic"), "4 Further dynamics", [
    r"$F=ma$ with a force that varies: write $a$ as $\frac{dv}{dt}$ or $v\frac{dv}{dx}$ and solve the differential equation.",
    r"Newton’s law of gravitation: $F=\frac{k}{x^2}$, with $k=mgR^2$ from the surface.",
    r"Simple harmonic motion: show that $\ddot x=-\omega^2x$, measuring from the equilibrium position. Then $v^2=\omega^2(a^2-x^2)$ and the period is $\frac{2\pi}{\omega}$."],
  [("Motion in a straight line with variable force", ["dy-var"]), ("Newton’s law of gravitation", ["dy-gra"]), ("Simple harmonic motion", ["dy-shm", "q5-shm"]), ("Horizontal oscillation", ["dy-shm"]), ("Vertical oscillation", ["dy-osc"])]),
// ================================================================ Decision Mathematics 1
ch!("d1-1", "Algorithms", "decision", 1.0, [], ("title", "Bubble Wrangler"), "1 Algorithms and graph theory", [
    r"Follow an algorithm line by line in a trace table.",
    r"Bubble sort compares neighbours. Stop after a pass with no swaps.",
    r"Quick sort: choose the middle item as the pivot (round up), split the list, and repeat on every sublist.",
    r"Bin packing: the lower bound is the total divided by the bin size, rounded up. First-fit decreasing usually does well.",
    r"Doubling the size of an $n^2$ problem takes about four times as long."],
  [("Using and understanding algorithms", ["al-flo"]), ("Flow charts", ["al-flo"]), ("Bubble sort", ["al-bub"]), ("Quick sort", ["al-qui"]), ("Bin-packing algorithms", ["al-bin", "d1-bin"]), ("Order of an algorithm", ["al-ord"])]),
ch!("d1-2", "Graphs and networks", "decision", 1.0, [], ("title", "Well Connected"), "1 Algorithms and graph theory", [
    r"The degrees add up to twice the number of edges, so the number of odd vertices is even.",
    r"A tree with $n$ vertices has $n-1$ edges. $K_n$ has $\frac{1}{2}n(n-1)$ edges.",
    r"Eulerian: every vertex even. Semi-Eulerian: exactly two odd vertices.",
    r"Planar: can be drawn with no edges crossing. A Hamiltonian cycle visits every vertex once and returns."],
  [("Modelling with graphs", ["gr-deg"]), ("Graph theory", ["gr-deg", "d1-gph"]), ("Special types of graph", ["gr-typ"]), ("Representing graphs and networks using matrices", ["gr-mat"]), ("The planarity algorithm", ["gr-typ"])]),
ch!("d1-3", "Algorithms on graphs", "decision", 1.5, ["d1-2"], ("title", "Shortest Path"), "2 Algorithms on graphs", [
    r"Kruskal: take the shortest arcs in order, skipping any that make a cycle.",
    r"Prim: grow one tree, always adding the shortest arc to a new vertex. It works on a matrix.",
    r"Dijkstra: give the smallest working value its final label, then update its neighbours.",
    r"Floyd finds the shortest route between every pair of vertices."],
  [("Kruskal’s algorithm", ["ne-mst"]), ("Prim’s algorithm", ["ne-mst"]), ("Applying Prim’s algorithm to a distance matrix", ["ne-pri"]), ("Using Dijkstra’s algorithm to find the shortest path", ["ne-dij"]), ("Floyd’s algorithm", ["ne-flo"])]),
ch!("d1-4", "Route inspection", "decision", 1.0, ["d1-3"], ("title", "Chinese Postie"), "3 Algorithms on graphs II", [
    r"To walk every arc and return, odd vertices must be joined in pairs by repeating arcs.",
    r"With four odd vertices there are three ways to pair them: work out all three and repeat the cheapest.",
    r"If you may start and finish at different vertices, leave the two odd ones that cost most to join."],
  [("Eulerian graphs", ["ri-all"]), ("Using the route inspection algorithm", ["ri-all", "d1-rte"]), ("Networks with more than four odd nodes", ["ri-two"])]),
ch!("d1-5", "The travelling salesman problem", "decision", 1.0, ["d1-3"], ("title", "Frequent Flyer"), "3 Algorithms on graphs II", [
    r"Visit every vertex and return. The classical problem visits each exactly once; the practical problem lets you pass through again.",
    r"Upper bound: twice the minimum spanning tree, improved by shortcuts, or the nearest neighbour algorithm. Take the smallest.",
    r"Lower bound: remove a vertex, find the minimum spanning tree of the rest and add the two shortest arcs from that vertex. Take the largest."],
  [("The classical and practical travelling salesman problems", ["ts-ub"]), ("Using a minimum spanning tree method to find an upper bound", ["ts-ub"]), ("Using a minimum spanning tree method to find a lower bound", ["ts-lb"]), ("Using the nearest neighbour algorithm to find an upper bound", ["ts-nn"])]),
ch!("d1-6", "Linear programming", "decision", 1.5, [], ("title", "Feasible Solution"), "5 Linear programming", [
    r"Define the variables, write the objective, then the constraints, and do not forget $x,y\ge0$.",
    r"The best value is at a vertex of the feasible region. Slide the objective line or test each vertex.",
    r"If whole numbers are needed, check integer points near the best vertex that are still inside the region."],
  [("Linear programming problems", ["lp-for"]), ("Graphical methods", ["lp-ver"]), ("Locating the optimal point", ["lp-ver", "d1-lpv"]), ("Solutions with integer values", ["lp-int"])]),
ch!("d1-7", "The simplex algorithm", "decision", 1.0, ["d1-6"], ("title", "Simplex Thinker"), "5 Linear programming", [
    r"Add a slack variable to each $\le$ constraint to make an equation.",
    r"Pivot column: the most negative entry in the profit row. Pivot row: the smallest positive ratio of value to entry.",
    r"Divide the pivot row by the pivot, then clear the rest of the column. Optimal when the profit row has no negatives.",
    r"For $\ge$ constraints subtract a surplus variable and add an artificial one, then use two stages or big-M."],
  [("Formulating linear programming problems", ["si-sla"]), ("The simplex method", ["si-piv"]), ("Problems requiring integer solutions", ["si-rea"]), ("Two-stage simplex method", ["si-rea"]), ("The big-M method", ["si-sla"])]),
ch!("d1-8", "Critical path analysis", "decision", 1.5, ["d1-2"], ("title", "Critical Thinker"), "4 Critical path analysis", [
    r"Early times: work forwards, taking the largest. Late times: work backwards, taking the smallest.",
    r"Total float = latest finish − earliest start − duration. Critical activities have no float.",
    r"A dummy keeps dependencies right, or stops two activities sharing both events.",
    r"Lower bound for workers: total of the durations divided by the critical time, rounded up."],
  [("Modelling a project", ["cr-dum"]), ("Dummy activities", ["cr-dum"]), ("Early and late event times", ["cr-tim"]), ("Critical activities", ["cr-tim"]), ("The float of an activity", ["cr-flo", "d1-cpa"]), ("Gantt charts", ["cr-flo"]), ("Resource histograms", ["cr-wor"]), ("Scheduling diagrams", ["cr-wor"])]),
// ================================================================ Decision Mathematics 2
ch!("d2-1", "Transportation problems", "decision", 1.0, [], ("title", "Logistician"), "1 Transportation problems", [
    r"Balance supply and demand with a dummy if needed.",
    r"North-west corner: fill from the top left, as much as possible each time. Expect $m+n-1$ cells.",
    r"Shadow costs: $R_i+K_j=C_{ij}$ on used cells, starting with $R_1=0$. Improvement index: $I_{ij}=C_{ij}-R_i-K_j$.",
    r"A negative index means the solution can improve: enter that cell and use the stepping-stone method."],
  [("The north-west corner method", ["tp-nw"]), ("Unbalanced problems and degenerate solutions", ["tp-nw"]), ("Finding an improved solution", ["tp-sha"]), ("The transportation algorithm", ["tp-sha"]), ("Formulating linear programming problems", ["tp-lp"])]),
ch!("d2-2", "Allocation problems", "decision", 1.0, [], ("title", "Hungarian Rhapsody"), "2 Allocation (assignment) problems", [
    r"Hungarian algorithm: reduce rows, then columns, then cover the zeros with as few lines as possible.",
    r"If the lines number $n$, allocate. If fewer, subtract the smallest uncovered value from uncovered cells and add it where lines cross.",
    r"To maximise, subtract every entry from the largest first. For incomplete data, use a very large cost."],
  [("The Hungarian algorithm", ["as-hun"]), ("Using a dummy", ["as-hun"]), ("Maximum profit allocation", ["as-max"]), ("Managing incomplete data", ["as-hun"]), ("Formulating allocation problems as linear programming problems", ["as-max"])]),
ch!("d2-3", "Flows in networks 1", "decision", 1.0, [], ("title", "Going with the Flow"), "3 Flows in networks", [
    r"Flow into a vertex equals flow out, except at the source and the sink. An arc is saturated when its flow equals its capacity.",
    r"The capacity of a cut counts only arcs going from the source side to the sink side.",
    r"Maximum flow = minimum cut."],
  [("Flows in networks", ["fl-val"]), ("Cuts and their capacity", ["fl-cut", "d2-cut"]), ("Finding an initial flow", ["fl-val"]), ("Flow-augmenting routes", ["fl-max"]), ("Maximum flow–minimum cut theorem", ["fl-max"])]),
ch!("d2-4", "Flows in networks 2", "decision", 1.0, ["d2-3"], ("title", "Supersink"), "3 Flows in networks", [
    r"With lower capacities, a cut’s capacity is the upper capacities going forwards minus the lower capacities coming back.",
    r"Several sources: add a supersource with arcs that can carry all each source can send. Several sinks: add a supersink.",
    r"A vertex with limited capacity is replaced by two vertices joined by an arc with that capacity."],
  [("Lower capacities", ["fl-low"]), ("Sources and sinks", ["fl-sup"]), ("Restricted capacity nodes", ["fl-sup"])]),
ch!("d2-5", "Dynamic programming", "decision", 1.0, [], ("title", "Backwards Thinker"), "4 Dynamic programming", [
    r"Bellman: any part of an optimal path is itself optimal.",
    r"Work backwards from the destination. At each state keep the best value and the action that gives it.",
    r"Minimax: make the longest arc as short as possible. Maximin: make the shortest arc as long as possible."],
  [("Shortest and longest path problems", ["dp-pat"]), ("Minimax and maximin problems", ["dp-max"]), ("Dynamic programming problems in table form", ["dp-tab"])]),
ch!("d2-6", "Game theory", "decision", 1.0, [], ("title", "Saddle Up"), "5 Game theory", [
    r"Pay-offs are written from the row player’s point of view.",
    r"Play safe: the row player takes the largest of the row minimums; the column player the smallest of the column maximums. If they are equal there is a stable solution (saddle point).",
    r"Delete a row that another row always beats, or a column that another always undercuts.",
    r"With no saddle point, mix: choose $p$ so that the expected pay-off is the same against each option."],
  [("Play-safe strategies and stable solutions", ["gt-saf"]), ("Reducing the pay-off matrix", ["gt-saf"]), ("Optimal strategies for games with no stable solution", ["gt-mix", "d2-gam"]), ("Converting games to linear programming problems", ["gt-lp"])]),
ch!("d2-7", "Recurrence relations", "decision", 1.0, [], ("title", "Once More"), "6 Recurrence relations", [
    r"Solution = complementary function + particular solution.",
    r"First order $u_n=au_{n-1}+b$: try $ca^n$ plus a constant. If $a=1$, try $bn$.",
    r"Second order: solve the auxiliary equation, then use two starting values."],
  [("Recurrence relations", ["rr-mod"]), ("Solving first-order recurrence relations", ["rr-one", "d2-loan"]), ("Solving second-order recurrence relations", ["rr-two"])]),
ch!("d2-8", "Decision analysis", "decision", 1.0, [], ("title", "Utility Player"), "7 Decision analysis", [
    r"Squares are decisions, circles are chance, triangles are pay-offs.",
    r"Work back from the right: the expected value at a circle, the best branch at a square.",
    r"Utility puts a value on money that reflects attitude to risk. Maximise expected utility instead of expected money."],
  [("Decision trees", ["da-tre", "d2-emv"]), ("Utility", ["da-uti"])]),
];

pub const THEMES: &[(&str, &str)] = &[("cartesian", "Cartesian"), ("paper", "Asymptote navy"), ("blueprint", "Blueprint"), ("chalkboard", "Chalkboard"), ("night", "Night shift"), ("highlighter", "Highlighter"), ("lcd", "Old calculator"), ("aurora", "Aurora")];

pub const PAPERS: &[Paper] = &[
    Paper { id: "p1", lv: "A2", code: "9FM0/01", name: "Paper 1: Core Pure Mathematics 1", mins: 90.0, marks: 75.0, parts: &[("core", 75.0)] },
    Paper { id: "p2", lv: "A2", code: "9FM0/02", name: "Paper 2: Core Pure Mathematics 2", mins: 90.0, marks: 75.0, parts: &[("core", 75.0)] },
    Paper { id: "p3", lv: "A2", code: "9FM0 option *", name: "Option 1: *", mins: 90.0, marks: 75.0, parts: &[("opt1", 75.0)] },
    Paper { id: "p4", lv: "A2", code: "9FM0 option *", name: "Option 2: *", mins: 90.0, marks: 75.0, parts: &[("opt2", 75.0)] },
    Paper { id: "a1", lv: "AS", code: "8FM0/01", name: "AS Paper 1: Core Pure Mathematics", mins: 100.0, marks: 80.0, parts: &[("core", 80.0)] },
    Paper { id: "a2", lv: "AS", code: "8FM0 options", name: "AS Paper 2: *", mins: 100.0, marks: 80.0, parts: &[("opt1", 40.0), ("opt2", 40.0)] }];

type Bounds = [(&'static str, f64)];
macro_rules! a2 { ($($x:literal)*) => { &[("A*", a2!(@0 $($x)*)), ("A", a2!(@1 $($x)*)), ("B", a2!(@2 $($x)*)), ("C", a2!(@3 $($x)*)), ("D", a2!(@4 $($x)*)), ("E", a2!(@5 $($x)*))] }; (@0 $a:literal $($r:literal)*) => { $a }; (@1 $z:literal $a:literal $($r:literal)*) => { $a }; (@2 $y:literal $z:literal $a:literal $($r:literal)*) => { $a }; (@3 $x:literal $y:literal $z:literal $a:literal $($r:literal)*) => { $a }; (@4 $w:literal $x:literal $y:literal $z:literal $a:literal $($r:literal)*) => { $a }; (@5 $v:literal $w:literal $x:literal $y:literal $z:literal $a:literal) => { $a } }
macro_rules! asl { ($a:literal $b:literal $c:literal $d:literal $e:literal) => { &[("A", $a), ("B", $b), ("C", $c), ("D", $d), ("E", $e)] } }
/// Edexcel subject boundaries, June 2026, for each pair of options: raw marks out of 300 (9FM0) and 160 (8FM0).
pub fn grades(lv: &str, mods: &[String]) -> (f64, &'static Bounds) {
    let pair = format!("{} {}", mods.first().map_or("", |m| m), mods.get(1).map_or("", |m| m));
    if lv == "AS" { return (160.0, match pair.as_str() { "fp1 fp2" => asl!(111.0 96.0 82.0 68.0 54.0), "fp1 fs1" => asl!(114.0 100.0 86.0 72.0 58.0), "fp1 fm1" => asl!(113.0 99.0 85.0 71.0 57.0), "fp1 d1" => asl!(111.0 97.0 83.0 69.0 56.0), "fs1 fm1" => asl!(119.0 105.0 91.0 78.0 65.0), "fs1 d1" => asl!(117.0 103.0 90.0 77.0 64.0), "fs1 fs2" => asl!(118.0 104.0 90.0 76.0 62.0), "fm1 d1" => asl!(116.0 102.0 89.0 76.0 63.0), "fm1 fm2" => asl!(118.0 104.0 90.0 76.0 63.0), "d1 d2" => asl!(112.0 98.0 84.0 70.0 57.0), _ => asl!(114.0 100.0 86.0 72.0 59.0) }); }
    (300.0, match pair.as_str() { "fp1 fp2" => a2!(263.0 237.0 200.0 163.0 127.0 91.0), "fp1 fs1" => a2!(275.0 251.0 213.0 176.0 139.0 102.0), "fp1 fm1" => a2!(273.0 247.0 210.0 173.0 136.0 99.0), "fp1 d1" => a2!(264.0 237.0 200.0 164.0 128.0 92.0), "fs1 fm1" => a2!(274.0 250.0 213.0 176.0 140.0 104.0), "fs1 d1" => a2!(265.0 240.0 204.0 168.0 132.0 97.0), "fs1 fs2" => a2!(271.0 245.0 210.0 175.0 140.0 105.0), "fm1 d1" => a2!(263.0 236.0 200.0 164.0 129.0 94.0), "fm1 fm2" => a2!(264.0 236.0 200.0 165.0 130.0 95.0), "d1 d2" => a2!(262.0 236.0 199.0 162.0 125.0 89.0), _ => a2!(268.0 242.0 205.0 169.0 133.0 97.0) })
}
