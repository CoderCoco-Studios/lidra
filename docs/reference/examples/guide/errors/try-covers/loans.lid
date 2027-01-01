module Loans "Tell a library what each reader owes."

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn total(first: Text, second: Text) -> Int fails BadLine {
  try read_days(first) + read_days(second)
}

fn all(lines: List<Text>) -> List<Int> fails BadLine {
  try lines.map(read_days)
}

fn safe(lines: List<Text>) -> List<Int> {
  lines.map(fn(line) {
    match read_days(line) {
      days => days
      BadLine => 0
    }
  })
}

fn run(terminal: system.Terminal) fails BadLine {
  const both = try total(first: "3", second: "4")
  const lenient = safe(["1", "x", "3"]).sum()
  terminal.print("{both} {lenient}")
  const sum = try all(["1", "x", "3"]).sum()
  terminal.print("{sum}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
