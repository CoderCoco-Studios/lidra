goal Counting "Count three shelves at the same time."

module Counting for Counting

import count_slowly from python "stock.py" for Counting
  together

fn main(terminal: Terminal, clock: Clock) fails PythonError {
  const start = clock.now()
  const counted = try ["tea", "milk", "cups"].map_together(fn(item) {
    try count_slowly(item)
  })
  terminal.print(counted.join(", "))
  terminal.print("{(clock.now() - start).whole_seconds()} seconds")
}
