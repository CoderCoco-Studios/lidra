module Loans "Tell a library what each reader owes."

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn main(terminal: system.Terminal) {
  const days = read_days("1")
  terminal.print("{days}")
}
