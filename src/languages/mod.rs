//! Libraries in other languages: one folder for each language, and in `imports` what they share. `called` is the
//! other way round: packages with which other languages call a library written in Lidra.

pub mod c;
/// Packages with which other languages call a library written in Lidra.
pub mod called;
pub mod go;
/// What every language's libraries share: finding them, their packages, their typings, and packages written in Lidra.
pub mod imports;
pub mod java;
pub mod js;
pub mod python;
pub mod rust;
