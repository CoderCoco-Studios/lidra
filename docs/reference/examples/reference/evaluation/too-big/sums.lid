module Sums "Show a sum that is too big."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const most = 9_223_372_036_854_775_807
  terminal.print("{most}")
  const more = most + settings.words.count
  terminal.print("{more}")
}
