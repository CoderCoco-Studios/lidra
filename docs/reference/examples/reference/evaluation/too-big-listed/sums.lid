goal Sums "Show a sum that says it can be too big."

module Sums for Sums

fn main(terminal: Terminal, settings: Settings) {
  const most = 9_223_372_036_854_775_807
  match most.plus(settings.words.count) {
    sum => terminal.print("{sum}")
    TooBig as problem => terminal.print("Caught: {problem.message}")
  }
}
