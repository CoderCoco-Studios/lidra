//! What every part of the tool uses, and that belongs to none of them.

/// JSON as the tool itself reads and writes it, for programs that speak it.
pub mod data;
/// Short stand-ins for a long text or many bytes.
pub mod fingerprint;
/// What every part of the tool has to call the same: files, folders, systems.
pub mod names;
/// Remembers which tests passed, in a `.lidra` folder beside the file.
pub mod remember;
