module Grower "Make tea with a Java class of our own."

import Tea from java "Tea.java"

fn run(terminal: system.Terminal) fails JavaError {
  terminal.print((try Tea.grower("Assam")) else "nobody")
  terminal.print((try Tea.grower("Sencha")) else "nobody")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
