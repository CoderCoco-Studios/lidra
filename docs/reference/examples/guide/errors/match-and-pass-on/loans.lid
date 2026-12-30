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

fn lenient(line: Text) -> Int fails BadLine {
  match checked(line) {
    days => days
    TooLate => 60
    BadLine as problem => fail problem
  }
}

fn main(terminal: Terminal) fails BadLine {
  const capped = try lenient("90")
  terminal.print("{capped}")
}
