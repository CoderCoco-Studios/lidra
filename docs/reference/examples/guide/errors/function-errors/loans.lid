goal Loans "Tell a library what each reader owes."

module Loans for Loans

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn twice<E>(line: Text, read: fn(Text) -> Int fails E) -> Int fails E {
  try read(line) * 2
}

fn or_zero<E>(line: Text, read: fn(Text) -> Int fails E) -> Int {
  match read(line) {
    days => days
    E as problem => problem.message.characters.count
  }
}

fn main(terminal: Terminal) fails BadLine {
  const doubled = try twice(line: "4", read: read_days)
  const plain = twice(
    line: "four",
    read: fn(line) { line.characters.count },
  )
  const counted = or_zero(line: "x", read: read_days)
  terminal.print("{doubled} {plain} {counted}")
}
