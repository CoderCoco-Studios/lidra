module Errors "Make tea with a Java class of our own."

import Tea from java "Tea.java"
  error Empty as NothingLeft

error NothingLeft "nothing is left"

fn main(terminal: system.Terminal) {
  match Tea.pour("pot") {
    NothingLeft => terminal.print("nothing is left")
    JavaError(said) => terminal.print(said)
    text => terminal.print(text)
  }
}
