module Largest "Keep books with a Rust file of our own."

import largest_whole from rust "shelf.rs"

fn main(terminal: Terminal) fails RustError {
  terminal.print("{try largest_whole([3, 9, 4])}")
}
