goal Tested "Divide by a value that was tested against zero."

module Tested for Tested

fn share(bill: Decimal, people: Int) -> Decimal {
  if people == 0 { return bill }
  bill / people
}
test share(bill: 100, people: 4) == 25
test share(bill: 100, people: 0) == 100

fn main(terminal: Terminal) { terminal.print("{share(bill: 100, people: 4)}") }
