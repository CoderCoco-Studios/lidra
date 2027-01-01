module Album "Keep photos in order."

import name from lidra "ann/photos"
  access Files

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name("trips/rome.png"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
