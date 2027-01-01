module Direct "Let a C library call the program."

import sum_each_with from c "bell.h"
  unsafe "It runs for every frame."

error TooFar(at: Int32) "{at} is too far"

fn careful(n: Int32) -> Int32 fails TooFar {
  if n == 2 { fail TooFar(n) }
  n
}

fn run(terminal: system.Terminal) fails CError, TooFar {
  terminal.print("{try sum_each_with(count: 4, step: careful)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError | TooFar as problem => system.exit(1, saying: problem.message)
  }
}
