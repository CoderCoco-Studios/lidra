goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn double(days: Int) -> Int fails BadLine { days * 2 }

fn main(terminal: Terminal) fails BadLine {
  const d = try double(1)
  terminal.print("{d}")
}
