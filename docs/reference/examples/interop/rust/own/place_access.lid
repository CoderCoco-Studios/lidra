module PlaceAccess "Keep books with a Rust file of our own."

import initials from rust "shelf.rs"
  access Network

fn run(terminal: system.Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
