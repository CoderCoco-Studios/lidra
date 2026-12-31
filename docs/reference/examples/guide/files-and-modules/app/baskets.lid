goal Baskets in Shop "Hold what a customer means to buy."
  rule small "A basket never holds more than three lines."

module Baskets for Baskets

export type Line {
  name: Text
  price: Decimal
}

const tea = Line(name: "Tea", price: 3)

export error BasketFull "A basket holds three lines at most."

export fn with_line(
  basket: List<Line>,
  line: Line,
) -> List<Line> fails BasketFull
  keeps small
{
  if basket.count >= 3 { fail BasketFull }
  basket.add(line)
}
test small: with_line(basket: [tea, tea, tea], line: tea) fails BasketFull

export fn total(basket: List<Line>) -> Decimal {
  var sum: Decimal = 0
  for line in basket { sum += line.price }
  sum
}
test total([Line(name: "Tea", price: 3), Line(name: "Cake", price: 4.5)]) == 7.5
