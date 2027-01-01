module Grower "Make tea with a Java class of our own."

import Tea from java "Tea.java"

fn main(terminal: Terminal) fails JavaError {
  terminal.print((try Tea.grower("Assam")) else "nobody")
  terminal.print((try Tea.grower("Sencha")) else "nobody")
}
