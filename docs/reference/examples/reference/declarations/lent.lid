goal Lent "Show a call that does not say shared."

module Lent for Lent

fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

fn filled() -> Int {
  var basket = ["tea"]
  add_line(basket, line: "milk")
  basket.count
}
