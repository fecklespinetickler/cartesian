//! Minimal JSON: the save file and the messages between the window and the logic.
use crate::maths::js;

#[derive(Clone, Debug, PartialEq, Default)]
pub enum J { #[default] Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
use J::*;

static NONE: J = Null;

impl From<f64> for J { fn from(x: f64) -> J { if x.is_finite() { Num(x) } else { Null } } }
impl From<usize> for J { fn from(x: usize) -> J { Num(x as f64) } }
impl From<u32> for J { fn from(x: u32) -> J { Num(x as f64) } }
impl From<i32> for J { fn from(x: i32) -> J { Num(x as f64) } }
impl From<bool> for J { fn from(x: bool) -> J { Bool(x) } }
impl From<&str> for J { fn from(x: &str) -> J { Str(x.into()) } }
impl From<String> for J { fn from(x: String) -> J { Str(x) } }
impl From<&String> for J { fn from(x: &String) -> J { Str(x.clone()) } }
impl<T: Into<J>> From<Vec<T>> for J { fn from(x: Vec<T>) -> J { Arr(x.into_iter().map(Into::into).collect()) } }
impl<T: Into<J>> From<Option<T>> for J { fn from(x: Option<T>) -> J { x.map_or(Null, Into::into) } }
/// `obj!{ "name" => value, ... }`
#[macro_export]
macro_rules! obj { ($($k:expr => $v:expr),* $(,)?) => { $crate::json::J::Obj(vec![$(($k.to_string(), $crate::json::J::from($v))),*]) } }

impl J {
    pub fn get(&self, k: &str) -> &J { if let Obj(o) = self { o.iter().find(|e| e.0 == k).map_or(&NONE, |e| &e.1) } else { &NONE } }
    pub fn at(&self, i: usize) -> &J { if let Arr(a) = self { a.get(i).unwrap_or(&NONE) } else { &NONE } }
    /// Mutable member, created when missing.
    pub fn entry(&mut self, k: &str) -> &mut J {
        if !matches!(self, Obj(_)) { *self = Obj(vec![]); }
        let Obj(o) = self else { unreachable!() };
        let i = o.iter().position(|e| e.0 == k).unwrap_or_else(|| { o.push((k.into(), Null)); o.len() - 1 }); &mut o[i].1
    }
    pub fn set(&mut self, k: &str, v: impl Into<J>) { *self.entry(k) = v.into(); }
    pub fn remove(&mut self, k: &str) { if let Obj(o) = self { o.retain(|e| e.0 != k); } }
    pub fn num(&self) -> Option<f64> { if let Num(x) = self { Some(*x) } else { None } }
    pub fn n(&self) -> f64 { self.num().unwrap_or(0.0) }
    pub fn s(&self) -> &str { if let Str(s) = self { s } else { "" } }
    pub fn b(&self) -> bool { match self { Bool(b) => *b, Null => false, Num(x) => *x != 0.0, Str(s) => !s.is_empty(), _ => true } }
    pub fn arr(&self) -> &[J] { if let Arr(a) = self { a } else { &[] } }
    pub fn arr_mut(&mut self) -> &mut Vec<J> { if !matches!(self, Arr(_)) { *self = Arr(vec![]); } let Arr(a) = self else { unreachable!() }; a }
    pub fn members(&self) -> &[(String, J)] { if let Obj(o) = self { o } else { &[] } }
    pub fn is_null(&self) -> bool { *self == Null }
    pub fn text(&self) -> String { let mut s = String::new(); self.write(&mut s); s }
    fn write(&self, o: &mut String) {
        match self {
            Null => o.push_str("null"), Bool(b) => o.push_str(if *b { "true" } else { "false" }), Num(x) => if x.is_finite() { o.push_str(&js(*x)) } else { o.push_str("null") },
            Str(s) => quote(s, o),
            Arr(a) => { o.push('['); for (i, x) in a.iter().enumerate() { if i > 0 { o.push(','); } x.write(o); } o.push(']'); }
            Obj(m) => { o.push('{'); for (i, (k, v)) in m.iter().enumerate() { if i > 0 { o.push(','); } quote(k, o); o.push(':'); v.write(o); } o.push('}'); }
        }
    }
    pub fn parse(s: &str) -> Result<J, String> { let mut p = P { s: s.trim_start_matches('\u{feff}').as_bytes(), i: 0, depth: 0 }; let v = p.value()?; p.ws(); if p.i < p.s.len() { return Err(format!("unexpected text at {}", p.i)); } Ok(v) }
}
fn quote(s: &str, o: &mut String) { o.push('"'); for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), '\r' => o.push_str("\\r"), '\t' => o.push_str("\\t"), '\u{2028}' | '\u{2029}' => o.push_str(&format!("\\u{:04x}", c as u32)), c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)), c => o.push(c) } } o.push('"'); }

struct P<'a> { s: &'a [u8], i: usize, depth: usize }
impl P<'_> {
    fn ws(&mut self) { while self.i < self.s.len() && self.s[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> u8 { self.ws(); self.s.get(self.i).copied().unwrap_or(0) }
    fn eat(&mut self, c: u8) -> Result<(), String> { if self.peek() == c { self.i += 1; Ok(()) } else { Err(format!("expected {} at {}", c as char, self.i)) } }
    fn word(&mut self, w: &str, v: J) -> Result<J, String> { if self.s[self.i..].starts_with(w.as_bytes()) { self.i += w.len(); Ok(v) } else { Err(format!("unexpected text at {}", self.i)) } }
    fn value(&mut self) -> Result<J, String> {
        self.depth += 1; if self.depth > 200 { return Err("nested too deeply".into()); }
        let v = match self.peek() {
            b'{' => { self.i += 1; let mut o = vec![]; if self.peek() == b'}' { self.i += 1; } else { loop { self.ws(); let k = self.string()?; self.eat(b':')?; o.push((k, self.value()?)); if self.peek() == b',' { self.i += 1; } else { self.eat(b'}')?; break; } } } Obj(o) }
            b'[' => { self.i += 1; let mut a = vec![]; if self.peek() == b']' { self.i += 1; } else { loop { a.push(self.value()?); if self.peek() == b',' { self.i += 1; } else { self.eat(b']')?; break; } } } Arr(a) }
            b'"' => Str(self.string()?), b't' => self.word("true", Bool(true))?, b'f' => self.word("false", Bool(false))?, b'n' => self.word("null", Null)?,
            _ => { let st = self.i; while self.i < self.s.len() && b"+-.eE0123456789".contains(&self.s[self.i]) { self.i += 1; } let t = std::str::from_utf8(&self.s[st..self.i]).unwrap_or(""); Num(t.parse::<f64>().map_err(|_| format!("bad value at {st}"))?) }
        };
        self.depth -= 1; Ok(v)
    }
    fn hex(&mut self) -> Result<u32, String> { let t = self.s.get(self.i..self.i + 4).and_then(|b| std::str::from_utf8(b).ok()).ok_or("bad escape")?; self.i += 4; u32::from_str_radix(t, 16).map_err(|_| "bad escape".into()) }
    fn string(&mut self) -> Result<String, String> {
        if self.s.get(self.i) != Some(&b'"') { return Err(format!("expected a string at {}", self.i)); } self.i += 1; let mut o: Vec<u8> = vec![];
        loop {
            let c = *self.s.get(self.i).ok_or("unfinished string")?; self.i += 1;
            match c {
                b'"' => return String::from_utf8(o).map_err(|_| "text is not UTF-8".into()),
                b'\\' => { let e = *self.s.get(self.i).ok_or("unfinished string")?; self.i += 1; let ch = match e { b'n' => '\n', b't' => '\t', b'r' => '\r', b'b' => '\u{8}', b'f' => '\u{c}', b'u' => { let mut h = self.hex()?; if (0xD800..0xDC00).contains(&h) && self.s[self.i..].starts_with(b"\\u") { self.i += 2; let l = self.hex()?; h = 0x10000 + ((h - 0xD800) << 10) + (l.wrapping_sub(0xDC00) & 0x3FF); } char::from_u32(h).unwrap_or('\u{fffd}') } x => x as char }; let mut b = [0; 4]; o.extend_from_slice(ch.encode_utf8(&mut b).as_bytes()); }
                c => o.push(c),
            }
        }
    }
}
