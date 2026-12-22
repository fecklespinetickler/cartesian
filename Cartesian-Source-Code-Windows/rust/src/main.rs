//! Asymptote: A-level Maths trainer for Pearson Edexcel 9MA0 and 8MA0.
#![allow(non_snake_case)]
#![cfg_attr(not(test), windows_subsystem = "windows")]
#[macro_use]
pub mod json;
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
pub mod arcade;
pub mod lessons;
pub mod mathml;
pub mod past;
pub mod maths;
pub mod quiz;
pub mod rpc;
pub mod server;
pub mod setup;
pub mod social;
pub mod state;
pub mod store;
pub mod view;
pub mod win;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

pub fn save_folder() -> PathBuf { PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join(edition::NAME) }
/// A short name for a save folder, so that only one window opens on each.
pub fn save_key(data: &Path) -> String { format!("{:08x}", data.to_string_lossy().to_lowercase().bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x01000193))) }

fn main() {
    let mut a = std::env::args().skip(1); let (mut alone, mut port, mut token, mut web) = (false, 0, String::new(), None); let mut data = save_folder();
    // A copy named like "Asymptote-Setup.exe" installs itself.
    let mut install = std::env::current_exe().ok().and_then(|e| Some(e.file_stem()?.to_string_lossy().to_lowercase().contains("setup"))).unwrap_or(false); let (mut removing, mut quiet, mut trial) = (false, false, None);
    // Developer switches: run from source files, or without a window.
    while let Some(k) = a.next() { match k.as_str() { "--uninstall" => { install = true; removing = true } "--quiet" => quiet = true, "--trial" => trial = a.next().map(PathBuf::from), "--server-only" => alone = true, "--web" => web = a.next().map(PathBuf::from), "--data" => if let Some(d) = a.next() { data = PathBuf::from(d) }, "--port" => port = a.next().and_then(|p| p.parse().ok()).unwrap_or(0), "--token" => token = a.next().unwrap_or_default(), _ => {} } }
    if install { std::process::exit(setup::run(removing, quiet, trial)); }
    if token.is_empty() { token = (0..6).map(|_| format!("{:08x}", maths::new_seed())).collect(); } if data.is_relative() { data = std::env::current_dir().unwrap_or_default().join(data); }
    let key = save_key(&data);
    let make = move || server::Server::start(port, token, data, web);
    if alone { if let Ok(s) = make() { println!("{}", s.url()); loop { std::thread::park(); } } } else { win::run(make, &key); }
}