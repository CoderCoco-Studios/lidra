//! The lines inside a function: names, values, calls, choices and work done at once.

/// Checks calls, the making of records and cases, and what stands after a dot.
pub mod calls;
/// Checks `if` and `match`, and keeps what each way through the code makes known.
pub mod choose;
/// Finds functions that call themselves, and checks that they say so and can stop.
pub mod circles;
/// What must be closed, such as an open file: only `with` opens and names it.
pub mod closing;
/// Checks expressions: values, operators, names, errors and functions as values.
pub mod express;
/// Checks lines of code: names, changes and loops.
pub mod lines;
/// Checks patterns, and that the branches of a `match` fit every value.
pub mod patterns;
/// Checks work that is done at once: the lines of a `together`, and `Locked` values.
pub mod together;
