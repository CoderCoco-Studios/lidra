goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int, most: Int) "{days} days is more than {most}."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn checked(line: Text) -> Int fails BadLine, TooLate {
  const days = try read_days(line)
  if days > 60 { fail TooLate(days, most: 60) }
  days
}

fn describe(line: Text) -> Text {
  match checked(line) {
    days => "{days} days late"
    BadLine(line: bad) => "Unreadable: {bad}"
    TooLate as problem => problem.message
  }
}

fn main(terminal: Terminal) {
  terminal.print(describe("12"))
  terminal.print(describe("soon"))
  terminal.print(describe("90"))
}
