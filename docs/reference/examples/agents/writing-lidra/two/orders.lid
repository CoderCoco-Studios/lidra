goal Orders "Add up what a customer ordered."

module Orders for Orders

export type Line {
  name: Text
  cost: Decimal
}

export fn total(lines: List<Line>) -> Decimal {
  var sum: Decimal = 0
  for line in lines { sum += line.cost }
  sum
}
test total([Line(name: "tea", cost: 2.50), Line(name: "milk", cost: 1)]) == 3.50
