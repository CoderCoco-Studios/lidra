module Prices "Show the prices a shop cares about."
  rule cheap_first "Prices under 10 at the start of the list are dropped."

import drop_while, chunk, sort_by_size from js "lodash"

fn dear(prices: List<Int>) -> List<Int> fails JSError {
  try drop_while(
    array: prices,
    predicate: fn(price) { price < 10 },
  )
}

fn run(terminal: system.Terminal) fails JSError {
  const left = try dear([4, 8, 12, 3, 20])
  terminal.print(left.map(fn(price) { "{price}" }).join(" "))
  const pairs = try chunk(array: left, size: 2)
  terminal.print("{pairs.count} rows")
  const names = try sort_by_size(
    collection: ["kettle", "tea", "milk"],
    by: fn(name) { name.characters.count },
  )
  terminal.print(names.join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test cheap_first: dear([4, 12, 3]) == [12, 3]
