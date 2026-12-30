goal Library "Keep books with a Rust file of our own."

module PlaceAccess for Library

import initials from rust "shelf.rs" for Library
  access Network

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
