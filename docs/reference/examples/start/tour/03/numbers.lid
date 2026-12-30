goal Numbers "Show that sums come out exact."

module Numbers for Numbers

fn main(terminal: Terminal) {
  terminal.print("{0.1 + 0.2}")
  if 0.1 + 0.2 == 0.3 { terminal.print("0.1 + 0.2 is 0.3") }
  terminal.print("{7 / 2}")
  terminal.print("{7.quotient(2)} remainder {7.remainder(2)}")
  terminal.print((10 / 3).to_text(places: 2))
  terminal.print("{2 + 3 * 4}")
}
