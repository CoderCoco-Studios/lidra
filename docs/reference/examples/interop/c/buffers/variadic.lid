module Variadic "Hand texts and bytes to C."

import total from c "text.h"

fn run(terminal: system.Terminal) fails CError {
  terminal.print("{try total(2)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
