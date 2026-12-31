goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int) "{days} days is too many."

fn checked(line: Text) -> Int fails BadLine, TooLate {
  match Int(line) {
    days => if days > 60 { fail TooLate(days) } else { days }
    NotANumber => fail BadLine(line)
  }
}

fn main(terminal: Terminal) {
  match checked("3") {
    days => terminal.print("{days}")
    BadLine as problem => terminal.print(problem.message)
  }
}
