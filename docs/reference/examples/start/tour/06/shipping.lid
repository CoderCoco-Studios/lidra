goal Shipping "Tell a customer what shipping costs."

module Shipping for Shipping

fn shipping(total: Decimal) -> Decimal {
  if total >= 50 { 0 } else { 5 }
}

fn main(terminal: Terminal) {
  const total = 62
  const words = if shipping(total) == 0 { "free" } else { "extra" }
  terminal.print("Shipping is {words}")
}
