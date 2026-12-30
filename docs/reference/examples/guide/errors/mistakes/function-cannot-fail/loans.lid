goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn strict(line: Text, read: fn(Text) -> Int) -> Int { read(line) }

fn main(terminal: Terminal) {
  const days = strict(line: "3", read: read_days)
  terminal.print("{days}")
}
