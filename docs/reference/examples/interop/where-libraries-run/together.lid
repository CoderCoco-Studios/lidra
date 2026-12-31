goal Shaky "Carry on when a library crashes."

module Together for Shaky

import counted, fall from c "shaky.h" for Shaky
  together

fn main(terminal: Terminal) fails CError {
  terminal.print("call {try counted()}")
  terminal.print("call {try counted()}")
  match fall() {
    CError(said) => terminal.print(said)
  }
  terminal.print("call {try counted()}")
}
