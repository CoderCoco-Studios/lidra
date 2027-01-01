module Loans "Tell a library what each reader owes."

error Closed "The library is closed."

fn open_door(hour: Int) fails Closed {
  if hour < 9 { fail Closed }
}

fn main(terminal: system.Terminal) {
  match open_door(7) {
    Closed as problem => terminal.print(problem.message)
  }
  match open_door(10) {
    Closed => terminal.print("closed")
  }
  terminal.print("done")
}
