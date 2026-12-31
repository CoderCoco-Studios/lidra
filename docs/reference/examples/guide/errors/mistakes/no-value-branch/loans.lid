goal Loans "Tell a library what each reader owes."

module Loans for Loans

error Closed "The library is closed."

fn open_door(hour: Int) fails Closed {
  if hour < 9 { fail Closed }
}

fn main(terminal: Terminal) {
  match open_door(7) {
    Closed as problem => terminal.print(problem.message)
    _ => terminal.print("open")
  }
}
