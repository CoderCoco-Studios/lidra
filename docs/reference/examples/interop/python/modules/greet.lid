module Greet "Greet a guest by name."

import hello from python "greetings" module "greetings.loud"

fn run(terminal: system.Terminal) fails PythonError {
  terminal.print(try hello("Ann"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
