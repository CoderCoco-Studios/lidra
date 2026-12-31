goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int) "{days} days is too many."
error Wrapped(why: Text) "Could not check: {why}"

fn checked(line: Text) -> Int fails BadLine, TooLate {
  match Int(line) {
    days => if days > 60 { fail TooLate(days) } else { days }
    NotANumber => fail BadLine(line)
  }
}

fn log(terminal: Terminal, problem: Error) {
  terminal.print("log: {problem.message}")
}

fn again(terminal: Terminal, line: Text) -> Int fails BadLine, TooLate {
  match checked(line) {
    days => days
    BadLine | TooLate as problem => {
      log(terminal, problem)
      fail problem
    }
  }
}

fn wrapped(line: Text) -> Int fails Wrapped {
  match checked(line) {
    days => days
    BadLine | TooLate as problem => fail Wrapped(problem.message)
  }
}

fn main(terminal: Terminal) {
  match again(terminal, line: "soon") {
    days => terminal.print("{days}")
    BadLine(line) => terminal.print("bad {line}")
    TooLate(days) => terminal.print("late {days}")
  }
  match wrapped("99") {
    days => terminal.print("{days}")
    Wrapped as problem => terminal.print(problem.message)
  }
}
