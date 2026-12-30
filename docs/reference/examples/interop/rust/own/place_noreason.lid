goal Library "Keep books with a Rust file of our own."

module PlaceNoreason for Library

import initials from rust "shelf.rs" for Library
  unsafe

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
