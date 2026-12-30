goal Basket "Show that a list is a value, changed by giving its name a new one."

module Basket for Basket

fn main(terminal: Terminal) {
  var basket = ["tea", "milk"]
  const before = basket
  basket = basket.add("jam")
  basket[0] = "green tea"
  const basket_now = basket.join(", ")
  const basket_before = before.join(", ")
  terminal.print("basket: {basket.count} items: {basket_now}")
  terminal.print("before: {before.count} items: {basket_before}")
  const fourth = basket[3] else "nothing"
  terminal.print("At position 3: {fourth}")
}
