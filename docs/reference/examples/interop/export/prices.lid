goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export type Order {
  lines: List<Line>
  code: Option<Text>
}

export error NoSuchCode(code: Text) "No offer has the code {code}."

export fn total(order: Order) -> Decimal fails NoSuchCode
  keeps never_negative
{
  var full: Decimal = 0
  for line in order.lines { full += line.price * line.count }
  match order.code {
    None => full
    Some("TEN") => full * 0.9
    Some(code) => fail NoSuchCode(code)
  }
}
test never_negative: total(Order(lines: [], code: None)) == 0
test total(Order(
  lines: [Line(name: "Tea", price: 2.50, count: 3)],
  code: Some("TEN"),
)) == 6.75

export fn in_cents(amount: Int, rate: Int = 100) -> Int { amount * rate }
test in_cents(9) == 900

export fn keep_those(
  lines: List<Line>,
  pick: fn(line: Line) -> Bool,
) -> List<Line> { lines.filter(pick) }
