module PlaceAccess "Keep books with a Rust file of our own."

import initials from rust "shelf.rs"
  access Network

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
