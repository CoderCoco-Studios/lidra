typings for c "bell.h"

type Bell freed by bell_free

fn sum_each(count: Int32, step: fn(Int32) -> Int32 fails if -1) -> Int32 fails if -1

fn sum_each_with(
  count: Int32,
  step: fn(data = None, n: Int32) -> Int32,
  data = None
) -> Int32 fails if -1

fn bell_on_ring(it: Bell, run: fn(Int32) kept by it)

fn bell_ring(it: Bell) -> Int32

fn bell_new() -> Bell
