module Rings "Let a C library call the program."

import sum_each,
  sum_each_with,
  bell_new,
  bell_on_ring,
  bell_ring from c "bell.h"

fn run(terminal: system.Terminal) fails CError {
  const all = try sum_each(
    count: 4,
    step: fn(n) { n },
  )
  const steps = try sum_each_with(
    count: 4,
    step: fn(n) {
      if n > 1 { n } else { 0 }
    },
  )
  terminal.print("{all} {steps}")

  const bell = try bell_new()
  try bell_on_ring(
    it: bell,
    run: fn(times) { terminal.print("ring {times}") },
  )
  const _ = try bell_ring(bell)
  const rings = try bell_ring(bell)
  terminal.print("{rings} rings")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
