goal Floats "Sort Float values by a key that has an order."

module Floats for Floats

fn in_order(sizes: List<Float>) -> List<Float> fails TooBig {
  try sizes.sorted_by(fn(size) { try (size * 1000).whole() })
}

fn main(terminal: Terminal) {
  const line = match in_order([Float(2.5), Float(0.125), Float(1)]) {
    sizes => sizes.map(fn(size) { "{size}" }).join(" ")
    TooBig as problem => problem.message
  }
  terminal.print(line)
}
