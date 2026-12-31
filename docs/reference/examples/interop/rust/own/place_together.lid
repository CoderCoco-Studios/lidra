goal Library "Keep books with a Rust file of our own."

module PlaceTogether for Library

import initials from rust "shelf.rs" for Library
  together

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
