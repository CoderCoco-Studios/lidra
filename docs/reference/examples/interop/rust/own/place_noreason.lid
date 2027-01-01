module PlaceNoreason "Keep books with a Rust file of our own."

import initials from rust "shelf.rs"
  unsafe

fn main(terminal: Terminal) fails RustError {
  terminal.print((try initials("ada lovelace")).join(""))
}
