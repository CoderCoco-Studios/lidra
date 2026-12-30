goal Prices "Tell a shop what an order costs."
  rule never_negative "A price is never below zero."

module Prices for Prices

error NoSuchTea(name: Text) "There is no tea called {name}."

const teas = ["green": 2.50, "black": 2.00]

export fn price(tea: Decimal, count: Int = 1, gift: Bool = false) -> Decimal
  keeps never_negative
{
  if gift or count < 0 { 0 } else { tea * count }
}
test never_negative: price(2.50, count: -3) == 0

fn price_of(name: Text) -> Decimal fails NoSuchTea {
  teas[name] else fail NoSuchTea(name)
}
test price_of("green") == 2.50
test price_of("mint") fails NoSuchTea("mint")

fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

fn main(terminal: Terminal) {
  var basket = ["green"]
  add_line(shared basket, line: "black")
  terminal.print("{basket.count} lines")
  terminal.print(
    "{price(2.50)} {price(2.50, count: 3)} {price(2.50, gift: true)}",
  )
  match price_of("mint") {
    found => terminal.print("{found}")
    NoSuchTea as problem => terminal.print(problem.message)
  }
}
