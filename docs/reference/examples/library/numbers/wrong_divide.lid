goal WrongDivide "Show a division that the checker refuses."

module WrongDivide for WrongDivide

fn share(bill: Decimal, people: Int) -> Decimal { bill / people }

fn main(terminal: Terminal) { terminal.print("{share(bill: 100, people: 4)}") }
