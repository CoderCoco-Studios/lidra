module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  var total = 10.0
  total += 5
  total -= 1
  total *= 2
  total /= 4
  terminal.print("{total}")
}
