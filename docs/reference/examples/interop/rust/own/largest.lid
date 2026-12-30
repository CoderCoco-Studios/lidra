goal Library "Keep books with a Rust file of our own."

module Largest for Library

import largest_whole from rust "shelf.rs" for Library

fn main(terminal: Terminal) fails RustError {
  terminal.print("{try largest_whole([3, 9, 4])}")
}
