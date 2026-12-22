//! The web version: every question, mark and grade from the same code as the Windows app, called from
//! the page instead of through a server. The page keeps the save; see ui/web.js.
#![allow(non_snake_case, dead_code)]
#[macro_use]
pub mod json;
pub mod arcade;
pub mod lessons;
pub mod ai;
pub mod answer;
pub mod api;
pub mod bank;
pub mod calc;
pub mod course;
pub mod deals;
pub mod dia;
pub mod edition;
pub mod exam;
pub mod expr;
pub mod feedback;
pub mod game;
pub mod graph;
pub mod mathml;
pub mod maths;
pub mod past;
pub mod quiz;
pub mod social;
pub mod state;
pub mod store;
pub mod view;
/// What the window does on Windows. Here the page does it, in standard Windows colours.
pub mod win {
    use crate::json::J;
    pub fn surroundings() -> J { obj! { "web" => true, "glass" => true, "clear" => true, "light" => "#005fb8", "dark" => "#60cdff" } }
    pub fn ready() {}
    pub fn refresh() {}
    pub fn open_settings() {}
    pub fn full(_: bool) {}
    pub fn open(_: &str) {}
}
use json::J;
use state::App;
use std::cell::RefCell;

thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; }
fn give(s: String) -> u64 { let b = s.into_bytes().into_boxed_slice(); let n = b.len() as u64; ((Box::into_raw(b) as *mut u8 as usize as u64) << 32) | n }
unsafe fn take(p: *mut u8, n: usize) -> String { String::from_utf8_lossy(&Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))).into_owned() }

/// Text crosses as bytes: the page asks for room, writes there, and frees what it is given back.
#[no_mangle] pub extern "C" fn room(n: usize) -> *mut u8 { Box::into_raw(vec![0u8; n].into_boxed_slice()) as *mut u8 }
#[no_mangle] pub unsafe extern "C" fn free_text(p: *mut u8, n: usize) { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(p, n))); }
/// Start from a save (or nothing). Answers 0 if it could not be read, and keeps what was open before.
#[no_mangle] pub unsafe extern "C" fn start(p: *mut u8, n: usize) -> u32 { let s = take(p, n); let a = if s.is_empty() { App::new(J::Obj(vec![])) } else { match store::unpack(&s) { Ok(x) => { let new = store::begin(&x.s); let fresh = new.is_some(); let mut a = App::new(new.unwrap_or(x.s)); a.rev = x.rev; if fresh { a.rev += 1.0; a.dirty = true; a.toast(store::BEGUN.to_string(), ""); } a } _ => return 0 } }; APP.with(|x| *x.borrow_mut() = Some(a)); 1 }
/// One command: its name, a line break, then its JSON.
#[no_mangle] pub unsafe extern "C" fn call(p: *mut u8, n: usize) -> u64 {
    let s = take(p, n); let (name, body) = s.split_once('\n').unwrap_or((&s, "")); let a = if body.is_empty() { J::Null } else { match J::parse(body) { Ok(a) => a, Err(e) => return give(obj! { "error" => e }.text()) } };
    give(match api::pure(name, &a) { Some(d) => obj! { "d" => d }, None => APP.with(|x| api::reply(x.borrow_mut().as_mut().unwrap(), name, &a)) }.text())
}
/// The save as text. With `all` 0, empty unless something has changed since the last time.
#[no_mangle] pub extern "C" fn save(all: u32) -> u64 { APP.with(|x| { let mut x = x.borrow_mut(); let a = x.as_mut().unwrap(); if all == 0 { if !a.dirty { return 0; } a.dirty = false; } give(a.packed()) }) }
