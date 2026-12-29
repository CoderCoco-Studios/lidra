//! Text into a syntax tree (the AST). `lex` splits a file into words, `reader` builds the tree out of them, and
//! `tree` says what that tree is made of. Nothing here knows what a name means: that is `check`.

/// What other languages call the things that Lidra's library does, so that a guess gets the name that Lidra uses.
pub mod guesses;
/// Writes a file in Lidra's one layout.
pub mod layout;
/// Splits a file into words, numbers, texts and signs.
pub mod lex;
/// What is wrong with a Lidra file, and how it is shown.
pub mod problem;
/// Reads a file's tokens into a tree.
pub mod reader;
/// The text of the files being checked, and places in it.
pub mod source;
/// What a Lidra file says, as a tree.
pub mod tree;
