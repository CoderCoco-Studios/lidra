module Stopping "Let a C library call the program."

import sum_each, sum_each_with, bell_new, bell_ring from c "bell.h"

error TooFar(at: Int32) "{at} is too far"

fn careful(n: Int32) -> Int32 fails TooFar {
  if n == 2 { fail TooFar(n) }
  n
}

fn run(terminal: system.Terminal) fails CError {
  const bell = try bell_new()
  const _ = try bell_ring(bell)

  match sum_each(count: 4, step: careful) {
    TooFar(at) => terminal.print("the library was told: stopped at {at}")
    CError(said) => terminal.print(said)
    sum => terminal.print("{sum}")
  }
  terminal.print("{try bell_ring(bell)} rings")

  match sum_each_with(count: 4, step: careful) {
    TooFar(at) => terminal.print("the library was stopped at {at}")
    CError(said) => terminal.print(said)
    sum => terminal.print("{sum}")
  }
  match bell_ring(bell) {
    CError(name, said) => terminal.print("{name}: {said}")
    rings => terminal.print("{rings} rings")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
