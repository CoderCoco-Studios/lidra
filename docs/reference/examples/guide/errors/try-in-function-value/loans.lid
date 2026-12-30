goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn all(lines: List<Text>) -> List<Int> fails BadLine {
  try lines.map(fn(line) { try read_days(line) * 2 })
}

fn main(terminal: Terminal) fails BadLine {
  const sum = try all(["1"])
  terminal.print("{sum.count}")
}
