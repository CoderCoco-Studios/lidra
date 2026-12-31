goal Visits "Count visits with a small C library."

module Visits for Visits

import bump from c "counter.c" for Visits
  together

test {
  together {
    const a = try bump(by: 1)
    const b = try bump(by: 1)
  }
  a > 0 and b > 0
}

fn main(terminal: Terminal) fails CError {
  const now = try bump(by: 1)
  terminal.print("{now}")
}
