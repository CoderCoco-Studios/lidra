goal Exact "Show which number types are exact."

module Exact for Exact

fn main(terminal: Terminal) {
  const tenth = 0.1
  const fifth = 0.2
  const approximate = Float(0.1) + Float(0.2)
  const third = 1 / 3
  terminal.print("Decimal: 0.1 + 0.2 = {tenth + fifth}")
  terminal.print("Float:   0.1 + 0.2 = {approximate}")
  terminal.print(
    "7 / 2 = {7 / 2}, 7.quotient(2) = {7.quotient(2)}, 7.remainder(2) = {7.remainder(2)}",
  )
  terminal.print("1 / 3 = {third}")
  terminal.print("2.50 * 3 = {2.50 * 3}")
}
