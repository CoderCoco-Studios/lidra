goal Lookup "Show the ways to use a value that may not be there."

module Lookup for Lookup

error NoPrice(item: Text) "There is no price for {item}."

fn price_of(prices: Map<Text, Decimal>, item: Text) -> Decimal fails NoPrice {
  prices[item] else fail NoPrice(item)
}
test price_of(prices: ["tea": 2.5], item: "tea") == 2.5
test price_of(prices: ["tea": 2.5], item: "jam") fails NoPrice("jam")

fn label(prices: Map<Text, Decimal>, item: Text) -> Text {
  match prices[item] {
    Some(price) => "{item}: {price.to_text(places: 2)}"
    None => "{item}: not sold"
  }
}

fn main(terminal: Terminal) {
  const prices = ["tea": 2.5, "milk": 1.2]
  const tea = prices["tea"] else 0
  const jam = prices["jam"] else 0
  terminal.print("tea {tea}, jam {jam}")
  if prices["milk"] is Some(milk) and milk < 2 {
    terminal.print("Milk is cheap: {milk}")
  }
  terminal.print(label(prices, item: "tea"))
  terminal.print(label(prices, item: "jam"))
  const first = prices["jam"] else prices["milk"] else 0
  terminal.print("The first one sold costs {first}")
}
