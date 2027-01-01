module Loans "Tell a library what each reader owes."

fn share(cents: Int, people: Int) -> Decimal fails DivideByZero {
  try cents / people
}

fn main(terminal: system.Terminal) {
  match share(cents: 1000, people: 0) {
    each => terminal.print("{each}")
    DivideByZero as problem => terminal.print(problem.message)
  }
}
