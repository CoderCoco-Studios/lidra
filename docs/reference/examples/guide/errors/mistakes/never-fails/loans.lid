module Loans "Tell a library what each reader owes."

error BadLine(line: Text) "Cannot read \"{line}\"."

fn double(days: Int) -> Int fails BadLine { days * 2 }

fn run(terminal: system.Terminal) fails BadLine {
  const d = try double(1)
  terminal.print("{d}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
