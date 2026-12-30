goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn total(lines: List<Text>) -> Int fails BadLine {
  try if lines.count > 0 { read_days(lines[0] else "") } else { 0 }
}

fn main(terminal: Terminal) fails BadLine {
  const sum = try total(["1"])
  terminal.print("{sum}")
}
