goal Loans "Tell a library what each reader owes."

module Loans for Loans

fn share(cents: Int, people: Int) -> Decimal fails DivideByZero {
  try cents / people
}

fn main(terminal: Terminal) {
  match share(cents: 1000, people: 0) {
    each => terminal.print("{each}")
    DivideByZero as problem => terminal.print(problem.message)
  }
}
