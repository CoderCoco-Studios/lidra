module App "Try it."

import Line, NoSuchCode, Order, total, twice, deep, keep_those from Prices

fn run(terminal: system.Terminal) fails NoSuchCode {
  const order = Order(id: 1, lines: [Line(name: "Tea", price: 2.5, count: 3)], code: Some("TEN"))
  const kept = keep_those(lines: order.lines, pick: fn(line) { line.count > 1 })
  terminal.print("{try total(order)} {twice(4)} {deep(9)} {kept.count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoSuchCode as problem => system.exit(1, saying: problem.message)
  }
}
