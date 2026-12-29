//! Whether values fit: types that agree, records built out of parts, and the forms of dates.

/// Makes types agree: works out what is open, widens numbers, and says what would make a value fit.
pub mod agree;
/// The forms that dates and times are written in: docs/intent/time.
pub mod forms;
/// What JSON can hold, and how dates and times are said in it.
pub mod json;
/// Types built out of parts: the fields and rules that a record gets from the records it includes, and what a function can ask of whatever has a part.
pub mod parts;
