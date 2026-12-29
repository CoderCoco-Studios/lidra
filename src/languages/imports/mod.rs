//! What every language's libraries share: finding the libraries that a program imports, their packages,
//! their typings, and packages written in Lidra.

/// The libraries in other languages that a program imports: finds their typings and packages, and says what they need when the program runs.
pub mod libraries;
/// Packages written in Lidra, pulled from the Git repositories that they live in.
pub mod lidra;
/// `packages.lid`: the packages of a program in other languages, their lock, and the runtimes they need.
pub mod packages;
/// Writes the typings of libraries from their own types: asks what a library offers, and picks what the program's calls use of it.
pub mod typer;
/// `lidra typings`: what the typings files are not sure about, and what may settle it.
pub mod unsure;
