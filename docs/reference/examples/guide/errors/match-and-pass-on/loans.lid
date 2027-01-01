module Loans "Tell a library what each reader owes."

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

fn run(terminal: system.Terminal) fails BadLine {
  const capped = try lenient("90")
  terminal.print("{capped}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
