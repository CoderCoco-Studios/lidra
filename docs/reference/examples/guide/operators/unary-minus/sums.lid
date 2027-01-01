module Sums "Show how Lidra works out a line."

fn main(terminal: system.Terminal) {
  const n = 3
  terminal.print("{-n.power(2)} {(-n).power(2)} {2 - -n}")
}
