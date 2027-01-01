module Loans "Tell a library what each reader owes."

error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn run(terminal: system.Terminal, settings: system.Settings) fails BadLine {
  const days = try read_days(settings.words.first() else "none")
  terminal.print("{days} days")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
