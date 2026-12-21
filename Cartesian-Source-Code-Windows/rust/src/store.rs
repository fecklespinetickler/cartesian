//! The save as text. Each one carries a number that goes up with every save and a checksum, so a damaged
//! or half-written copy is recognised and the newest good one can be chosen.
use crate::course::CHAPTERS;
use crate::edition::NAME;
use crate::json::J;
use crate::state::xp_level;

fn checksum(s: &str) -> String { format!("{:016x}", s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))) }
pub struct Save { pub s: J, pub rev: f64, pub at: f64 }
pub fn pack(s: &J, rev: f64, at: f64) -> String { let d = s.text(); format!("{{\"app\":\"{}\",\"rev\":{rev},\"at\":{at},\"sum\":\"{}\",\"data\":{d}}}", crate::edition::ID, checksum(&d)) }
/// Read a save: this format, or the plain one that earlier versions wrote.
pub fn unpack(text: &str) -> Result<Save, String> {
    let j = J::parse(text.trim_start_matches('\u{feff}').trim()).map_err(|_| format!("That file is damaged or is not a save from {NAME}."))?; let d = j.get("data"); let app = j.get("app").s(); if !app.is_empty() && app != crate::edition::ID { return Err(format!("That save is from the other app, not from {NAME}.")); }
    let x = if d.is_null() { Save { s: j, rev: 0.0, at: 0.0 } } else { if checksum(&d.text()) != j.get("sum").s() { return Err("That save is damaged: its checksum does not match.".into()); } Save { s: d.clone(), rev: j.get("rev").n(), at: j.get("at").n() } };
    if !matches!(x.s, J::Obj(_)) || x.s.get("v").num().is_none() { return Err(format!("That is not a save from {NAME}.")); } if x.s.get("v").n() > crate::state::VERSION { return Err(format!("That save was made by a newer version of {NAME}.")); } Ok(x)
}
/// Gauss starts everyone afresh. Given a save from an earlier release, a new one that keeps only how the
/// app looks and sounds; the old one should then be put with the backups. None if the save is already new.
pub fn begin(old: &J) -> Option<J> { let v = old.get("v").num()?; if v >= crate::state::VERSION { return None; } let mut s = crate::state::fresh(); for k in crate::state::PREFS { let x = old.get(k); if !x.is_null() { s.set(k, x.clone()); } } Some(s) }
pub const BEGUN: &str = "Asymptote Gauss starts everyone afresh. Your old progress is in Settings, under Backups.";
/// One line about a save, for choosing between backups.
pub fn brief(x: &Save) -> J { let c = x.s.get("ch"); obj! { "v" => x.s.get("v").clone(), "rev" => x.rev, "at" => x.at, "name" => x.s.get("name").s(), "level" => xp_level(x.s.get("xp").n()), "done" => CHAPTERS.iter().filter(|z| c.get(z.id).get("stars").n() > 0.0).count(), "mocks" => x.s.get("exams").arr().iter().filter(|e| e.get("state").s() == "done").count() } }
