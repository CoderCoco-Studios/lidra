goal Halves "Show a bug in one task of a block."

module Halves for Halves

fn left(terminal: Terminal, pieces: Int, eaten: Int) -> Int {
  terminal.print("eating {eaten} of {pieces}")
  if eaten > pieces { bug "Nobody eats more than there is." }
  pieces - eaten
}

fn main(terminal: Terminal) {
  together {
    const first = left(terminal, pieces: 8, eaten: 2)
    const second = left(terminal, pieces: 8, eaten: 9)
    const third = left(terminal, pieces: 9, eaten: 3)
  }
  terminal.print("{first} {second} {third}")
}
