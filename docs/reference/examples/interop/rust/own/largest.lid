module Largest "Keep books with a Rust file of our own."

import largest_whole from rust "shelf.rs"

fn run(terminal: system.Terminal) fails RustError {
  terminal.print("{try largest_whole([3, 9, 4])}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
