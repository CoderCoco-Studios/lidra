goal Prices "Work out what an order costs."
  rule never_negative "A total is never below zero."

module Prices for Prices

export error NoSuchCode(code: Text) "No offer has the code {code}."

export error Spoiled(line: Line, days: Int) "It is {days} days too old."

export type Line {
  name: Text
  price: Decimal
  count: Int
}

export type Order {
  lines: List<Line>
  code: Option<Text>
}

export const most_lines: Int = 100

export const samples: List<Line> = [Line(name: "Tea", price: 2.50, count: 3)]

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

test never_negative: total(Order(lines: [], code: None)) == 0

export fn twice(n: Int, times: Int = 2) -> Int { n * times }

export recursive fn deep(n: Int) -> Int
  ends "Each call has a smaller n."
{
  if n <= 0 { 0 } else { 1 + deep(n - 1) }
}

export fn keep_those(
  lines: List<Line>,
  pick: fn(line: Line) -> Bool,
) -> List<Line> { lines.filter(pick) }

export fn check_all(lines: List<Line>, look: fn(line: Line) fails Spoiled)
  fails Spoiled
{
  for line in lines { try look(line) }
}

export fn oldest(first: Option<Line>, second: Option<Line>) -> Option<Line> {
  if first is None { second } else { first }
}

export fn beside(
  lines: List<Line>,
  price: fn(line: Line) -> Decimal fails Spoiled,
) -> List<Decimal>
  fails Spoiled
{
  try lines.map_together(
    do: fn(line) { try price(line) * line.count },
    limit: 8,
  )
}

export fn wait_forever() -> Int {
  const never: Queue<Int> = Queue(limit: 1)
  never.put(1)
  never.put(2)
  0
}
