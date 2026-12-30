goal Kitchen "Make tea with a Java class of our own."

module Direct for Kitchen

import Tea from java "Tea.java" for Kitchen
  unsafe "It is quick."

fn main(terminal: Terminal) fails JavaError {
  terminal.print("{try Tea.cups()}")
}
