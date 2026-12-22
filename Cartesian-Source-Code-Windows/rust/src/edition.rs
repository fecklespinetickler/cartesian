//! Which of the two apps this build is. They share all their code; the `fm` feature swaps the course,
//! the questions and the names. ui/js/edition.js holds the same choice for the screens.
#[cfg(not(feature = "fm"))]
mod this {
    pub const FM: bool = false;
    pub const ID: &str = "asymptote";
    pub const NAME: &str = "Asymptote";
    /// The other app. One account serves both.
    pub const OTHER: &str = "Cartesian";
    /// How papers name the subject.
    pub const SUBJECT: &str = "Maths";
    /// The colour theme every copy starts with, and how the rewards page describes it.
    pub const THEME: (&str, &str) = ("paper", "Navy and yellow");
    pub const CODES: [&str; 2] = ["8MA0", "9MA0"];
    pub const ICON: &str = include_str!("../ui/icon.svg");
}
#[cfg(feature = "fm")]
mod this {
    pub const FM: bool = true;
    pub const ID: &str = "cartesian";
    pub const NAME: &str = "Cartesian";
    pub const OTHER: &str = "Asymptote";
    pub const SUBJECT: &str = "Further Maths";
    pub const THEME: (&str, &str) = ("cartesian", "Deep green and gold");
    pub const CODES: [&str; 2] = ["8FM0", "9FM0"];
    pub const ICON: &str = include_str!("../ui/icon-fm.svg");
}
pub use this::*;
