module Together "Carry on when a library crashes."

import counted, fall from c "shaky.h"
  together

fn main(terminal: Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}
