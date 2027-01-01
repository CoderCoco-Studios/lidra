module Generic "Keep books with a Rust file of our own."

import largest from rust "shelf.rs"

fn run(terminal: system.Terminal) fails RustError {
  terminal.print("{try largest([1, 2, 3])}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
