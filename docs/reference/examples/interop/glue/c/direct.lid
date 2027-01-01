module Direct "Let a C library call the program."

import sum_each_with from c "bell.h"
  unsafe "It runs for every frame."

error TooFar(at: Int32) "{at} is too far"

fn careful(n: Int32) -> Int32 fails TooFar {
  if n == 2 { fail TooFar(n) }
  n
}

fn main(terminal: Terminal) fails CError, TooFar {
  terminal.print("{try sum_each_with(count: 4, step: careful)}")
}
