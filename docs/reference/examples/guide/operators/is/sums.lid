goal Sums "Show how Lidra works out a line."

module Sums for Sums

type Payment = Cash | Card(last4: Text)

fn main(terminal: Terminal) {
  const payment = Card("4242")
  const names = ["Ann", "Bo"]
  const by_card = payment is Card(_)
  terminal.print(if by_card { "card" } else { "cash" })
  if payment is Card(last4) and last4 != "0000" {
    terminal.print("ends {last4}")
  }
  if names[1] is Some(second) { terminal.print(second) }
  if names.count is 1 to 3 { terminal.print("a few") }
}
