module Visits "Count visits with a small C library."

import bump from c "counter.c"
  together

test {
  together {
    const a = try bump(by: 1)
    const b = try bump(by: 1)
  }
  a > 0 and b > 0
}

fn run(terminal: system.Terminal) fails CError {
  const now = try bump(by: 1)
  terminal.print("{now}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
