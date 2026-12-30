goal Shaky "Carry on when a library crashes."

module Unsafe for Shaky

import counted, fall from c "shaky.h" for Shaky
  unsafe "It runs for every frame."

fn main(terminal: Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}
