goal App "Try it."

module App for App

import Line, NoSuchCode, Order, total, twice, deep, keep_those from Prices

fn main(terminal: Terminal) fails NoSuchCode {
  const order = Order(id: 1, lines: [Line(name: "Tea", price: 2.5, count: 3)], code: Some("TEN"))
  const kept = keep_those(lines: order.lines, pick: fn(line) { line.count > 1 })
  terminal.print("{try total(order)} {twice(4)} {deep(9)} {kept.count}")
}
