module Generic "Keep books with a Rust file of our own."

import largest from rust "shelf.rs"

fn main(terminal: Terminal) fails RustError {
  terminal.print("{try largest([1, 2, 3])}")
}
