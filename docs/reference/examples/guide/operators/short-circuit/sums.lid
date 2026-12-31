goal Sums "Show how Lidra works out a line."

module Sums for Sums

fn main(terminal: Terminal, settings: Settings) {
  const count = settings.words.count
  const few = count != 0 and 10 / count > 2
  const share = if count == 0 { 0 } else { 10 / count }
  terminal.print(if few { "few" } else { "none or many" })
  terminal.print("{share}")
}
