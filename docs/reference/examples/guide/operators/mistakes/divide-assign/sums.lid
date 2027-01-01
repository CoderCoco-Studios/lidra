module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal, settings: system.Settings) {
  var total = 10.0
  total /= 4
  total /= settings.words.count
  terminal.print("{total}")
}
