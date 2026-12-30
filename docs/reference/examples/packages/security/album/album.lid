goal Album "Keep photos in order."

module Album for Album

import name from lidra "ann/photos" for Album
  access Files

fn main(terminal: Terminal) fails JSError {
  terminal.print(try name("trips/rome.png"))
}
