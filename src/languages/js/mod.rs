//! JavaScript libraries, for a web page and for WebAssembly.

/// Views that a file in JavaScript draws: `import view`.
pub mod brought;
/// Compiles JavaScript libraries into programs for the command line that are WebAssembly, with Porffor and Clang.
pub mod compiled;
/// Finds out which JavaScript libraries fit a web page, and puts them into one file for it.
pub mod webjs;
