goal Library "Keep books with a Rust file of our own."

module Generic for Library

import largest from rust "shelf.rs" for Library

fn main(terminal: Terminal) fails RustError {
  terminal.print("{try largest([1, 2, 3])}")
}
