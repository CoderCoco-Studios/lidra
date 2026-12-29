//! C libraries.

/// C libraries: finds them, asks what their headers leave open, holds their typings to the headers, and builds the C that calls them.
pub mod clang;
/// Reads a C header with Clang: which functions it has, and what they take and give.
pub mod header;
/// Reads what ThreadSanitizer and Valgrind say about the libraries they watch.
pub mod races;
/// Compiles a C library to WebAssembly and that back to C, so that it can be part of a program and still reach nothing of it.
pub mod seal;
/// C libraries that come as source: fetches them, and keeps their lines in the lock.
pub mod sources;
