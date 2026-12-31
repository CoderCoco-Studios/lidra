goal Sums "Show how Lidra works out a line."

module Sums for Sums

type Payment = Cash | Card(last4: Text)

fn main(terminal: Terminal) {
  const payment = Card("4242")
  const card = payment is Card(last4)
  terminal.print(if card { "card" } else { "cash" })
}
