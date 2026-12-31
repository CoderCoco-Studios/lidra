goal Sums "Show how Lidra works out a line."

module Sums for Sums

type Payment = Cash | Card(last4: Text)

fn main(terminal: Terminal) {
  const payment = Card("4242")
  if not (payment is Card(last4)) { terminal.print("cash {last4}") }
}
