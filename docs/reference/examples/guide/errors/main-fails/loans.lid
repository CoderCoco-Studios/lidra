goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn main(terminal: Terminal, settings: Settings) fails BadLine {
  const days = try read_days(settings.words.first() else "none")
  terminal.print("{days} days")
}
