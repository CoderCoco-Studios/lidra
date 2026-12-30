goal Library "Keep books with a Rust file of our own."

module PlaceUnsafe for Library

import initials from rust "shelf.rs" for Library
  unsafe "It runs for every key that is pressed."

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
