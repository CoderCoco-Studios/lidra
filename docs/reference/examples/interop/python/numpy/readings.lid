module Readings "Add up a long list of readings quickly."
  rule total "A million readings of 0.5 add up to 500000."

import sum, cumsum from python "numpy"
  access none

fn readings(count: Int) -> List<Float> {
  var all: List<Float> = []
  for _ in 1 to count { all = all.add(0.5) }
  all
}

fn total(all: List<Float>) -> Float fails PythonError { try sum(a: all) }

fn run(terminal: system.Terminal) fails PythonError {
  const all = readings(1000000)
  terminal.print("{try total(all)}")
  const running = try cumsum(a: all)
  const last = try running.item([999999])
  terminal.print("{last}")
  const copied = try running.tolist()
  terminal.print("{copied.count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}

test total: total(readings(1000000)).near(other: 500000.0, within: 0.001)
