module Unsafe "Carry on when a library crashes."

import counted, fall from c "shaky.h"
  unsafe "It runs for every frame."

fn run(terminal: system.Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
