module Sealed "Carry on when a library crashes."

import counted, fall from c "shaky.h"

fn main(terminal: Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}
