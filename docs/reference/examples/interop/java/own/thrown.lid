goal Kitchen "Make tea with a Java class of our own."

module Thrown for Kitchen

import Tea from java "Tea.java" for Kitchen

fn main(terminal: Terminal) {
  match Tea.pour("pot") {
    JavaError(library, name, code, said, trace) => {
      terminal.print("library: {library}")
      terminal.print("name: {name}")
      terminal.print("code: {code}")
      terminal.print("said: {said}")
      terminal.print("trace: {trace}")
    }
    text => terminal.print(text)
  }
}
