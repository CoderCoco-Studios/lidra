module Greet "Greet a guest by name."

import hello from python "greetings" module "greetings.loud"

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try hello("Ann"))
}
