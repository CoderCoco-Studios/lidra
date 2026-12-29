//! A checked program as steps that know neither C nor LLVM, which every output is written from.

/// The code of one function as a tree: values, places, calls, and the lines around them.
pub mod code;
/// The steps of one function, and where each value's memory is let go.
pub mod ir;
/// The types that a generic function of another language is called with.
pub mod kinds;
/// Turns checked code into steps, one function at a time: a Lidra function for the types it is used with, a function value, a const, a rule or a test.
pub mod lower;
/// What each part of a program needs, by name.
pub mod names;
/// What each type can do: keep, drop, compare, show, and the rest.
pub mod parts;
/// The names of types and functions, how each type is laid out, and what has been made.
pub mod shapes;
