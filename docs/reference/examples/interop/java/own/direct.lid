module Direct "Make tea with a Java class of our own."

import Tea from java "Tea.java"
  unsafe "It is quick."

fn main(terminal: Terminal) fails JavaError {
  terminal.print("{try Tea.cups()}")
}
