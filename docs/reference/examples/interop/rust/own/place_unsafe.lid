module PlaceUnsafe "Keep books with a Rust file of our own."

import initials from rust "shelf.rs"
  unsafe "It runs for every key that is pressed."

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
