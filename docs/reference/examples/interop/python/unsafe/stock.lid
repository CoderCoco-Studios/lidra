module Stock "Reserve what a customer orders."

import reserve from python "stock.py"
  unsafe "It is called for every order."

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try reserve("kettles"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
