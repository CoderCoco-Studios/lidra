goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export error NoSuchCode(code: Text) "No offer has this code."

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export type Order {
  id: Int
  lines: List<Line>
  code: Option<Text>
}

export fn total(order: Order) -> Decimal fails NoSuchCode
  keeps never_negative
{
  const off = match order.code {
    Some(code) => try rate(code)
    None => 0
  }
  var sum: Decimal = 0
  for line in order.lines { sum += line.price * line.count }
  sum * (1 - off)
}

fn rate(code: Text) -> Decimal fails NoSuchCode {
  if code != "TEN" { fail NoSuchCode(code) }
  0.1
}

test never_negative: total(Order(id: 1, lines: [], code: None)) == 0

export fn twice(n: Int) -> Int { n * 2 }

export recursive fn deep(n: Int) -> Int
  ends "Each call has a smaller n."
{
  if n <= 0 { 0 } else { 1 + deep(n - 1) }
}

export fn keep_those(lines: List<Line>, pick: fn(Line) -> Bool) -> List<Line> {
  lines.filter(pick)
}
