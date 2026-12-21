//! A LaTeX subset to MathML, which the web view draws natively.
use crate::maths::esc;

fn sym(k: &str) -> Option<&'static str> {
    Some(match k {
        "times" => "×", "cdot" => "⋅", "div" => "÷", "pm" => "±", "mp" => "∓", "le" | "leq" => "≤", "ge" | "geq" => "≥", "ne" | "neq" => "≠", "approx" => "≈", "equiv" => "≡", "sim" => "∼", "to" | "rightarrow" => "→", "implies" => "⟹", "Rightarrow" => "⇒", "iff" => "⇔",
        "infty" => "∞", "in" => "∈", "notin" => "∉", "cap" => "∩", "cup" => "∪", "subset" => "⊂", "partial" => "∂", "ldots" | "dots" => "…", "cdots" => "⋯", "lt" => "<", "gt" => ">", "mid" => "|", "perp" => "⊥", "angle" => "∠", "degree" => "°", "colon" => ":", "therefore" => "∴", "propto" => "∝", "setminus" => "∖", "emptyset" => "∅", "prime" => "′", "mapsto" => "↦", "circ" => "∘", "ast" => "∗", "oplus" => "⊕", "subseteq" => "⊆", "cong" => "≅", "wedge" => "∧",
        _ => return None,
    })
}
fn greek(k: &str) -> Option<&'static str> {
    Some(match k { "alpha" => "α", "beta" => "β", "gamma" => "γ", "delta" => "δ", "epsilon" => "ε", "theta" => "θ", "lambda" => "λ", "mu" => "μ", "nu" => "ν", "pi" => "π", "rho" => "ρ", "sigma" => "σ", "tau" => "τ", "phi" => "φ", "chi" => "χ", "psi" => "ψ", "omega" => "ω", "Delta" => "Δ", "Sigma" => "Σ", "Phi" => "Φ", "Omega" => "Ω", "Pi" => "Π", "Gamma" => "Γ", "Lambda" => "Λ", "eta" => "η", "xi" => "ξ", "kappa" => "κ", _ => return None })
}
const OPS: &[&str] = & ["sinh", "cosh", "tanh", "sech", "cosech", "coth", "arsinh", "arcosh", "artanh", "arg", "Re", "Im", "det", "gcd", "Var", "Cov","sin", "cos", "tan", "sec", "cosec", "cot", "arcsin", "arccos", "arctan", "ln", "log", "lim", "max", "min", "exp", "floor"];
const SP: &str = "<mspace width=\"0.17em\"></mspace>";

struct M { s: Vec<char>, i: usize, display: bool }
type R = Result<String, String>;

impl M {
    fn at(&self, k: usize) -> char { self.s.get(self.i + k).copied().unwrap_or('\0') }
    fn looking(&self, p: &str) -> bool { p.chars().enumerate().all(|(k, c)| self.at(k) == c) }
    fn ws(&mut self) { while self.at(0).is_whitespace() { self.i += 1; } }
    fn cmd(&mut self) -> String { self.i += 1; let st = self.i; while self.at(0).is_ascii_alphabetic() { self.i += 1; } if self.i == st { self.i += 1; } self.s[st..self.i.min(self.s.len())].iter().collect() }
    fn raw(&mut self) -> String { self.ws(); if self.at(0) != '{' { self.i += 1; return self.s[self.i - 1].to_string(); } let (st, mut d) = (self.i + 1, 0); loop { match self.at(0) { '{' => d += 1, '}' => d -= 1, '\0' => break, _ => {} } self.i += 1; if d == 0 { break; } } self.s[st..self.i - 1].iter().collect() }
    fn row(a: Vec<String>) -> String { if a.len() == 1 { a.into_iter().next().unwrap() } else { format!("<mrow>{}</mrow>", a.concat()) } }
    fn group(&mut self) -> R { self.ws(); if self.at(0) == '{' { self.i += 1; let r = self.seq('}')?; self.i += 1; return Ok(M::row(r)); } self.atom() }
    fn delim(&mut self) -> String { self.ws(); let d = if self.at(0) == '\\' { self.cmd() } else { self.i += 1; self.s[self.i - 1].to_string() }; if d == "." { String::new() } else { esc(&d) } }
    fn seq(&mut self, stop: char) -> Result<Vec<String>, String> {
        let mut o = vec![];
        loop {
            self.ws(); let c = self.at(0);
            if c == '\0' || c == stop || c == '&' || self.looking("\\\\") || self.looking("\\end") || (self.looking("\\right") && !self.at(6).is_ascii_lowercase()) { return Ok(o); }
            let a = self.atom()?; o.push(self.scripts(a)?);
        }
    }
    fn scripts(&mut self, mut base: String) -> R {
        let (mut sub, mut sup) = (None, None); self.ws();
        loop {
            match self.at(0) {
                '^' => { self.i += 1; sup = Some(self.group()?); } '_' => { self.i += 1; sub = Some(self.group()?); }
                '\'' => { let mut n = String::new(); while self.at(0) == '\'' { n.push('′'); self.i += 1; } base = format!("<mrow>{base}<mo lspace=\"0\" rspace=\"0.05em\">{}</mo></mrow>", n.replace("′′", "″")); }
                _ => break,
            }
            self.ws();
        }
        let under = base.contains("data-big") && (self.display || base.contains("lim")); let f = base.contains("data-fn");
        let r = match (sub, sup) {
            (None, None) => return Ok(base),
            (Some(a), None) => { let t = if under { "munder" } else { "msub" }; format!("<{t}>{base}{a}</{t}>") }
            (None, Some(b)) => { let t = if under { "mover" } else { "msup" }; format!("<{t}>{base}{b}</{t}>") }
            (Some(a), Some(b)) => { let t = if under { "munderover" } else { "msubsup" }; format!("<{t}>{base}{a}{b}</{t}>") }
        };
        Ok(if f { format!("<mrow>{}{SP}</mrow>", r.replace("<mspace data-sp=\"1\" width=\"0.17em\"></mspace>", "")) } else { r })
    }
    fn table(&mut self, end: &str) -> R {
        let mut rows: Vec<Vec<String>> = vec![vec![]];
        loop { let c = M::row(self.seq('\0')?); rows.last_mut().unwrap().push(c); if self.at(0) == '&' { self.i += 1; } else if self.looking("\\\\") { self.i += 2; rows.push(vec![]); } else { break; } }
        while self.at(0) != '}' { if self.at(0) == '\0' { return Err("unclosed table".into()); } self.i += 1; } self.i += 1;
        let al = end == "cases" || end == "aligned";
        Ok(format!("<mtable class=\"{end}\">{}</mtable>", rows.iter().map(|r| format!("<mtr>{}</mtr>", r.iter().enumerate().map(|(n, c)| format!("<mtd{}>{c}</mtd>", if al { format!(" style=\"text-align:{}\"", if end == "aligned" && n == 0 { "right" } else { "left" }) } else { String::new() })).collect::<String>())).collect::<String>()))
    }
    /// Is a minus sign at this position a sign rather than a subtraction?
    fn prefix(&self) -> bool {
        let t: String = self.s[..self.i - 1].iter().collect(); let t = t.trim_end();
        match t.chars().last() { None => return true, Some(c) if "([{=<>,+-&~".contains(c) => return true, _ => {} }
        ["le", "ge", "ne", "lt", "gt", "times", "cdot", "div", "in", "approx", "equiv", "to", "quad", "qquad", "implies", "iff", "Rightarrow", ",", ";"].iter().any(|k| t.ends_with(&format!("\\{k}")))
    }
    fn atom(&mut self) -> R {
        self.ws(); let c = self.at(0);
        if c == '\0' { return Ok(String::new()); }
        if c.is_ascii_digit() {
            let st = self.i; while self.at(0).is_ascii_digit() || (self.at(0) == '.' && self.at(1).is_ascii_digit()) { self.i += 1; }
            while self.at(0) == ',' && (1..4).all(|k| self.at(k).is_ascii_digit()) && !self.at(4).is_ascii_digit() { self.i += 4; }
            return Ok(format!("<mn>{}</mn>", self.s[st..self.i].iter().collect::<String>()));
        }
        if c == '{' { return self.group(); }
        if c.is_ascii_alphabetic() { self.i += 1; return Ok(format!("<mi>{c}</mi>")); }
        if c == '\\' {
            let k = self.cmd(); let over = |b: String, m: &str, s: bool| format!("<mover accent=\"true\">{b}<mo{}>{m}</mo></mover>", if s { " stretchy=\"true\"" } else { "" });
            return Ok(match k.as_str() {
                "frac" | "dfrac" | "tfrac" => { let (a, b) = (self.group()?, self.group()?); format!("<mfrac{}>{a}{b}</mfrac>", if k == "dfrac" { " displaystyle=\"true\"" } else { "" }) }
                "binom" => { let (a, b) = (self.group()?, self.group()?); format!("<mrow><mo>(</mo><mfrac linethickness=\"0\">{a}{b}</mfrac><mo>)</mo></mrow>") }
                "sqrt" => { self.ws(); if self.at(0) == '[' { self.i += 1; let n = M::row(self.seq(']')?); self.i += 1; format!("<mroot>{}{n}</mroot>", self.group()?) } else { format!("<msqrt>{}</msqrt>", self.group()?) } }
                "operatorname" => format!("<mrow data-fn=\"1\"><mi>{}</mi><mspace data-sp=\"1\" width=\"0.17em\"></mspace></mrow>", esc(&self.raw())),
                "pmod" => format!("<mrow><mspace width=\"0.5em\"></mspace><mo stretchy=\"false\">(</mo><mtext>mod\u{a0}</mtext>{}<mo stretchy=\"false\">)</mo></mrow>", self.group()?),
                "text" | "mathrm" => format!("<mtext>{}</mtext>", esc(&self.raw()).replace(' ', "\u{a0}")),
                "mathbf" | "vec" => format!("<mi class=\"vb\" mathvariant=\"normal\">{}</mi>", esc(&self.raw())),
                "mathbb" => { let g = self.raw(); format!("<mi mathvariant=\"normal\">{}</mi>", match g.as_str() { "R" => "ℝ", "Z" => "ℤ", "N" => "ℕ", "Q" => "ℚ", x => x }) }
                "overline" | "bar" => over(self.group()?, "‾", true), "overrightarrow" => over(self.group()?, "→", true), "hat" => over(self.group()?, "^", false), "dot" => over(self.group()?, ".", false), "ddot" => over(self.group()?, "..", false),
                "left" => { let a = self.delim(); let r = self.seq('\0')?; self.i += 6; let b = self.delim(); let d = |x: String, f: &str| if x.is_empty() { x } else { format!("<mo stretchy=\"true\" form=\"{f}\">{x}</mo>") }; format!("<mrow>{}{}{}</mrow>", d(a, "prefix"), r.concat(), d(b, "postfix")) }
                "begin" => { let e = self.raw(); let t = self.table(&e)?; match e.as_str() { "pmatrix" => format!("<mrow><mo stretchy=\"true\">(</mo>{t}<mo stretchy=\"true\">)</mo></mrow>"), "cases" => format!("<mrow><mo stretchy=\"true\">{{</mo>{t}</mrow>"), _ => t } }
                "int" => "<mo data-int=\"1\">∫</mo>".into(), "sum" => "<mo data-big=\"1\">∑</mo>".into(), "lim" => "<mo data-big=\"1\">lim</mo>".into(),
                "bigg" | "Big" | "big" => format!("<mo stretchy=\"false\" class=\"big\">{}</mo>", self.delim()),
                "quad" => "<mspace width=\"1em\"></mspace>".into(), "qquad" => "<mspace width=\"2em\"></mspace>".into(), "," | ";" | " " => "<mspace width=\"0.2em\"></mspace>".into(), "!" => String::new(),
                "|" => BAR.into(), "{" | "}" | "%" => format!("<mo stretchy=\"false\">{k}</mo>"),
                _ if OPS.contains(&k.as_str()) => format!("<mrow data-fn=\"1\"><mi>{k}</mi><mspace data-sp=\"1\" width=\"0.17em\"></mspace></mrow>"),
                _ => if let Some(g) = greek(&k) { format!("<mi>{g}</mi>") } else if let Some(x) = sym(&k) { format!("<mo>{}</mo>", esc(x)) } else { return Err(format!("Unknown LaTeX command \\{k}")); }
            });
        }
        self.i += 1;
        Ok(match c { '|' => BAR.into(), '(' | ')' | '[' | ']' => format!("<mo stretchy=\"false\">{c}</mo>"), '-' => if self.prefix() { "<mo form=\"prefix\">−</mo>".into() } else { "<mo>−</mo>".into() }, '~' => "<mspace width=\"0.25em\"></mspace>".into(), c => format!("<mo>{}</mo>", esc(&c.to_string())) })
    }
}
/// A bar for |x| and P(A|B), without the wide spacing of a relation.
const BAR: &str = "<mo stretchy=\"false\" lspace=\"0.06em\" rspace=\"0.06em\">|</mo>";
pub fn try_mathml(src: &str, display: bool) -> R {
    let mut m = M { s: src.chars().collect(), i: 0, display }; let b = m.seq('\0')?;
    if m.i < m.s.len() { return Err(format!("LaTeX stopped at “{}”", m.s[m.i..].iter().take(20).collect::<String>())); }
    Ok(format!("<math{}><mrow>{}</mrow></math>", if display { " display=\"block\"" } else { "" }, b.concat()))
}
pub fn mathml(s: &str) -> String { try_mathml(s, false).unwrap_or_else(|e| format!("<span class=\"texerr\">{}: {}</span>", esc(&e), esc(s))) }
/// Text with `$inline$` and `$$display$$` mathematics. The text itself is the app's own HTML.
pub fn rich(s: &str) -> String {
    let (mut o, mut r) = (String::new(), s);
    while let Some(a) = r.find('$') {
        o.push_str(&r[..a]); let d = r[a..].starts_with("$$"); let k = if d { 2 } else { 1 }; let b = &r[a + k..];
        match b.find(if d { "$$" } else { "$" }) { Some(e) if e > 0 => { o.push_str(&try_mathml(&b[..e], d).unwrap_or_else(|x| format!("<span class=\"texerr\">{}</span>", esc(&x)))); r = &b[e + k..]; } _ => { o.push('$'); r = &r[a + 1..]; } }
    }
    o + r
}
