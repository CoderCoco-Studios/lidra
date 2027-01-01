module Sums "Show how Lidra works out a line."

fn run(terminal: system.Terminal, settings: system.Settings) fails DivideByZero {
  const count = settings.words.count
  const sum = 1 + try 10 / count
  terminal.print("{sum}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    DivideByZero as problem => system.exit(1, saying: problem.message)
  }
}
