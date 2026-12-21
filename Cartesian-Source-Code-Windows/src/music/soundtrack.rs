//! Copies the Opus sound out of Matroska videos (.mkv, .webm) into small sound-only .webm files, with nothing
//! re-encoded, then joins them into one pack that build.ps1 puts at the end of the app.
//!
//! soundtrack FOLDER-OF-VIDEOS OUTPUT-FOLDER
//!
//! The pack is the files one after another, then each one's length (8 bytes), how many there are (4 bytes) and MAGIC.
use std::{env, fs, io::Write, path::Path};
const MAGIC: &[u8; 8] = b"ASYMUSIC";

/// A number whose first byte says how long it is. With `keep`, the length marker stays, as it does in an element's name.
fn vint(b: &[u8], at: usize, keep: bool) -> Option<(u64, usize)> {
    let f = *b.get(at)?; let n = f.leading_zeros() as usize + 1; if n > 8 || at + n > b.len() { return None; }
    let mut v = if keep { f as u64 } else { f as u64 & ((1u64 << (8 - n)) - 1) }; for x in &b[at + 1..at + n] { v = v << 8 | *x as u64; }
    Some((if !keep && v == (1u64 << (7 * n)) - 1 { u64::MAX } else { v }, n))
}
/// The elements directly inside b, as (name, contents).
fn parts(b: &[u8]) -> Vec<(u64, &[u8])> {
    let (mut o, mut i) = (vec![], 0);
    while let Some((id, n)) = vint(b, i, true) { let Some((len, m)) = vint(b, i + n, false) else { break }; let a = i + n + m; let e = if len == u64::MAX { b.len() } else { a.saturating_add(len as usize).min(b.len()) }; o.push((id, &b[a..e])); i = e; if i >= b.len() { break; } } o
}
fn num(b: &[u8]) -> u64 { b.iter().fold(0, |a, x| a << 8 | *x as u64) }
fn put(id: u32, body: &[u8]) -> Vec<u8> { let b = id.to_be_bytes(); let mut o = b[b.iter().position(|x| *x != 0).unwrap_or(3)..].to_vec(); o.extend_from_slice(&(body.len() as u64 | 1 << 56).to_be_bytes()); o.extend_from_slice(body); o }

fn sound(v: &[u8]) -> Result<(Vec<u8>, f64), String> {
    let top = parts(v); let seg = top.iter().find(|p| p.0 == 0x18538067).ok_or("no video data")?.1; let seg = parts(seg);
    let (mut scale, mut track, mut entry, mut frames) = (1_000_000u64, 0, vec![], Vec::<(i64, &[u8])>::new());
    for (id, b) in &seg { match *id {
        0x1549A966 => for (i, x) in parts(b) { if i == 0x2AD7B1 { scale = num(x); } },
        0x1654AE6B if track == 0 => for (i, t) in parts(b) { if i != 0xAE { continue; } let t = parts(t); if !t.iter().any(|x| x.0 == 0x86 && x.1.starts_with(b"A_OPUS")) { continue; }
            track = num(t.iter().find(|x| x.0 == 0xD7).ok_or("no track number")?.1); if t.iter().any(|x| x.0 == 0x6D80) { return Err("the sound is packed in a way this cannot read".into()); }
            entry = [put(0xD7, &[1]), put(0x73C5, &[1]), put(0x83, &[2]), put(0x9C, &[0])].concat(); for (i, x) in t { if [0x86, 0x63A2, 0xE1, 0x56AA, 0x56BB].contains(&i) { entry.extend(put(i as u32, x)); } } break; },
        0x1F43B675 => { let c = parts(b); let base = c.iter().find(|x| x.0 == 0xE7).map_or(0, |x| num(x.1)) as i64;
            for (i, x) in c { let groups; let blocks: Vec<&[u8]> = match i { 0xA3 => vec![x], 0xA0 => { groups = parts(x); groups.iter().filter(|g| g.0 == 0xA1).map(|g| g.1).collect() } _ => continue };
                for k in blocks { let (n, m) = vint(k, 0, false).ok_or("a damaged block")?; if n != track || k.len() < m + 3 { continue; } if k[m + 2] & 6 != 0 { return Err("laced blocks".into()); } frames.push((base + i16::from_be_bytes([k[m], k[m + 1]]) as i64, &k[m + 3..])); } } }
        _ => {} } }
    if frames.is_empty() { return Err("no Opus sound in it".into()); }
    let ms = |t: i64| t as f64 * scale as f64 / 1e6; let long = ms(frames.last().unwrap().0) + 20.0;
    let mut body = put(0x1549A966, &[put(0x2AD7B1, &1_000_000u32.to_be_bytes()), put(0x4489, &long.to_be_bytes()), put(0x4D80, b"Asymptote"), put(0x5741, b"Asymptote")].concat()); body.extend(put(0x1654AE6B, &put(0xAE, &entry)));
    let mut i = 0; while i < frames.len() { let t0 = ms(frames[i].0).max(0.0) as u64; let mut c = put(0xE7, &t0.to_be_bytes()); while i < frames.len() { let d = ms(frames[i].0) as i64 - t0 as i64; if d >= 5000 { break; } let mut b = vec![0x81]; b.extend((d as i16).to_be_bytes()); b.push(0x80); b.extend_from_slice(frames[i].1); c.extend(put(0xA3, &b)); i += 1; } body.extend(put(0x1F43B675, &c)); }
    let mut o = put(0x1A45DFA3, &[put(0x4286, &[1]), put(0x42F7, &[1]), put(0x42F2, &[4]), put(0x42F3, &[8]), put(0x4282, b"webm"), put(0x4287, &[4]), put(0x4285, &[2])].concat()); o.extend(put(0x18538067, &body)); Ok((o, long / 1000.0))
}

fn main() {
    let a: Vec<String> = env::args().collect(); if a.len() != 3 { eprintln!("soundtrack FOLDER-OF-VIDEOS OUTPUT-FOLDER"); std::process::exit(2); } let out = Path::new(&a[2]); fs::create_dir_all(out).expect("the output folder");
    let mut from: Vec<_> = fs::read_dir(&a[1]).expect("the folder of videos").flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("mkv") || x.eq_ignore_ascii_case("webm"))).collect(); from.sort();
    let (mut pack, mut sizes, mut secs) = (fs::File::create(out.join("soundtrack.pack")).expect("the pack"), vec![], 0.0);
    for p in &from { match fs::read(p).map_err(|e| e.to_string()).and_then(|v| sound(&v)) { Ok((s, t)) => { fs::write(out.join(format!("{:02}.webm", sizes.len() + 1)), &s).expect("a track"); pack.write_all(&s).expect("the pack"); sizes.push(s.len() as u64); secs += t; } Err(e) => println!("Left out {}: {e}", p.file_name().unwrap().to_string_lossy()) } }
    for n in &sizes { pack.write_all(&n.to_le_bytes()).expect("the pack"); } pack.write_all(&(sizes.len() as u32).to_le_bytes()).and_then(|_| pack.write_all(MAGIC)).expect("the pack");
    println!("{} of {} tracks, {:.0} minutes, {:.0} MB", sizes.len(), from.len(), secs / 60.0, sizes.iter().sum::<u64>() as f64 / 1048576.0);
}
