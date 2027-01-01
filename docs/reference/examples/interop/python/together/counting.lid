module Counting "Count three shelves at the same time."

import count_slowly from python "stock.py"
  together

fn run(terminal: system.Terminal, clock: system.Clock) fails PythonError {
  const start = clock.now()
  const counted = try ["tea", "milk", "cups"].map_together(fn(item) {
    try count_slowly(item)
  })
  terminal.print(counted.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} seconds")
}

fn main(terminal: system.Terminal, clock: system.Clock) exits 1 {
  match run(terminal, clock) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
