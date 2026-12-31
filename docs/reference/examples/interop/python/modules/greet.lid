goal Greet "Greet a guest by name."

module Greet for Greet

import hello from python "greetings" module "greetings.loud" for Greet

fn main(terminal: Terminal) fails PythonError {
  terminal.print(try hello("Ann"))
}
