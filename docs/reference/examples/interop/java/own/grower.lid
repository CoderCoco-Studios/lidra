goal Kitchen "Make tea with a Java class of our own."

module Grower for Kitchen

import Tea from java "Tea.java" for Kitchen

fn main(terminal: Terminal) fails JavaError {
  terminal.print((try Tea.grower("Assam")) else "nobody")
  terminal.print((try Tea.grower("Sencha")) else "nobody")
}
