//! The compiler: what a program travels through, from text to something that runs.
//!
//! text → `ast` → `check` → `steps` → `output` → a program

/// Text into a syntax tree (the AST).
pub mod ast;
/// The tree into a checked program: every name found, every type known.
pub mod check;
/// Steps into a program that runs.
pub mod output;
/// The checked program into steps, one function at a time.
pub mod steps;
