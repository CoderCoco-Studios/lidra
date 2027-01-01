module Album "Keep photos in order."

import name from lidra "ann/photos"
  access Files

fn main(terminal: Terminal) fails JSError {
  terminal.print(try name("trips/rome.png"))
}
