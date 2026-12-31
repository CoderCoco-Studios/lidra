goal Stock "Reserve what a customer orders."

module Stock for Stock

import reserve from python "stock.py" for Stock
  unsafe "It is called for every order."

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try reserve("kettles"))
}
