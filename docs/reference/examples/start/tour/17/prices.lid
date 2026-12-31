goal Prices "Show a price list with tax."

module Prices for Prices

fn with_tax(price: Decimal) -> Decimal { price * 1.2 }

fn main(terminal: Terminal) {
  const prices = [2.50, 10, 40]
  const taxed = prices.map(with_tax)
  const cheap = taxed.filter(fn(price) { price < 20 })
  const double = fn(price: Decimal) { price * 2 }
  terminal.print(taxed.map(fn(price) { "{price}" }).join(", "))
  terminal.print("{cheap.count} are cheap, and they add up to {cheap.sum()}")
  terminal.print("{double(4)}")
}
