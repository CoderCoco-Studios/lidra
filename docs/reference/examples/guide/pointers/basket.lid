module Basket "Fill a shopping basket, and never past its limit."
  rule small "A basket never holds more than three lines."

type Line {
  name: Text
  price: Decimal
}

type Order {
  buyer: Text
  lines: List<Line>
}

error BasketFull "A basket holds three lines at most."

fn add_line(shared basket: List<Line>, line: Line) fails BasketFull
  keeps small
{
  basket = basket.add(line)
  if basket.count > 3 { fail BasketFull }
}
test small {
  const tea = Line(name: "Tea", price: 3)
  var mine = [tea, tea, tea]
  match add_line(basket: shared mine, line: tea) {
    BasketFull => {}
  }
  mine.count == 3
}

fn swap(shared left: Int, shared right: Int) {
  const kept = left
  left = right
  right = kept
}
test {
  var low = 9
  var high = 1
  swap(left: shared low, right: shared high)
  low == 1 and high == 9
}

fn run(terminal: system.Terminal) fails BasketFull {
  const tea = Line(name: "Tea", price: 3)
  var mine: List<Line> = []
  try add_line(basket: shared mine, line: tea)
  terminal.print("{mine.count} line")

  var order = Order(buyer: "Ann", lines: [])
  try add_line(basket: shared order.lines, line: tea)
  try add_line(basket: shared order.lines, line: tea)
  terminal.print("{order.buyer} has {order.lines.count} lines")

  var scores = [1, 2, 3]
  swap(left: shared scores[0], right: shared scores[2])
  terminal.print(scores.map(fn(n) { "{n}" }).join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BasketFull as problem => system.exit(1, saying: problem.message)
  }
}
