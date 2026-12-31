goal Kitchen "Make tea with a Java class of our own."

module Errors for Kitchen

import Tea from java "Tea.java" for Kitchen
  error Empty as NothingLeft

error NothingLeft "nothing is left"

fn main(terminal: Terminal) {
  match Tea.pour("pot") {
    NothingLeft => terminal.print("nothing is left")
    JavaError(said) => terminal.print(said)
    text => terminal.print(text)
  }
}
