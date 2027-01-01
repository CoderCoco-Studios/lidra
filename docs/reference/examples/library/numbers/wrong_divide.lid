module WrongDivide "Show a division that the checker refuses."

fn share(bill: Decimal, people: Int) -> Decimal { bill / people }

fn main(terminal: system.Terminal) {
  terminal.print("{share(bill: 100, people: 4)}")
}
