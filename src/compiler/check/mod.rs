//! A tree into a checked program: every name found, every type known. `checker` is where it starts,
//! `typed` is what comes out, and `world` is everything the files declare. The folders hold what checks one subject:
//! `code`, `types`, `tests` and `screens`.

/// Finds everything wrong with the code of a program that could be read, and works out the type of every value.
pub mod checker;
/// The lines inside a function: names, values, calls, choices and work done at once.
pub mod code;
/// Finds everything the files declare, before any code is checked.
pub mod declare;
/// A value of a library, read from the bytes in which it crosses to another language.
pub mod held;
/// What a program is for, and which code and tests stand behind it.
pub mod intent;
/// The tools that a program offers to agents, and what the checker tells an agent of each.
pub mod offers;
/// Views and how they look.
pub mod screens;
/// What a library offers to other languages.
pub mod surface;
/// What a program's tests say: their claims, what stands in for the real thing, and the places that are counted.
pub mod tests;
/// A checked program: every name found, every type known.
pub mod typed;
/// Whether values fit: types that agree, records built out of parts, and the forms of dates.
pub mod types;
/// Everything the files of a program declare.
pub mod world;
