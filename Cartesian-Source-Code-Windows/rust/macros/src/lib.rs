//! `t!(r"Solve $${a}x=${b}$")`: text with `${expression}` gaps. Plain braces need no escaping,
//! which matters because almost every question contains LaTeX.
use proc_macro::{TokenStream, TokenTree};

#[proc_macro]
pub fn t(input: TokenStream) -> TokenStream {
    let lit = match input.into_iter().next() { Some(TokenTree::Literal(l)) => l.to_string(), _ => panic!("t! needs one string literal") };
    let (raw, hashes) = match lit.strip_prefix('r') {
        Some(x) => { let h = x.chars().take_while(|c| *c == '#').count(); (x[h + 1..x.len() - h - 1].to_string(), h + 1) }
        None => { let s = &lit[1..lit.len() - 1]; assert!(!s.contains('\\'), "use a raw string in t!"); (s.to_string(), 1) }
    };
    let h = "#".repeat(hashes + 1);
    let c: Vec<char> = raw.chars().collect();
    let (mut out, mut text, mut i) = (String::from("{ let mut s__ = String::new(); "), String::new(), 0);
    let flush = |text: &mut String, out: &mut String| { if !text.is_empty() { out.push_str(&format!("s__.push_str(r{h}\"{text}\"{h}); ")); text.clear(); } };
    while i < c.len() {
        if c[i] == '$' && c.get(i + 1) == Some(&'{') {
            flush(&mut text, &mut out);
            let (start, mut depth, mut j) = (i + 2, 1, i + 2);
            while depth > 0 {
                match c[j] {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    '"' => {
                        let n = c[..j].iter().rev().take_while(|x| **x == '#').count();
                        let is_raw = j > n && c[j - n - 1] == 'r';
                        j += 1;
                        loop {
                            if c[j] == '\\' && !is_raw { j += 2; continue; }
                            if c[j] == '"' && (!is_raw || (0..n).all(|k| c.get(j + 1 + k) == Some(&'#'))) { break; }
                            j += 1;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            let e: String = c[start..j - 1].iter().collect();
            out.push_str(&format!("crate::maths::Put::put(&({e}), &mut s__); "));
            i = j;
        } else { text.push(c[i]); i += 1; }
    }
    flush(&mut text, &mut out);
    out.push_str("s__ }");
    out.parse().unwrap_or_else(|e| panic!("bad expression in t!: {e}\n{out}"))
}