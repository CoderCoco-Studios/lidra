goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export error NoLines "An order has one line or more."

export fn total(lines: List<Line>) -> Decimal fails NoLines
  keeps never_negative
{
  if lines.is_empty() { fail NoLines }
  lines.map(fn(line) { line.price * line.count })
    .sum()
    .within(low: 0, high: 1000000)
}
test never_negative: total([Line(name: "Refund", price: -2, count: 1)]) == 0
test total([Line(name: "Tea", price: 2.50, count: 3)]) == 7.50
test total([]) fails NoLines
