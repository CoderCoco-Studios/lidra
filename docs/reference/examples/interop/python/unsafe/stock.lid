module Stock "Reserve what a customer orders."

import reserve from python "stock.py"
  unsafe "It is called for every order."

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try reserve("kettles"))
}
