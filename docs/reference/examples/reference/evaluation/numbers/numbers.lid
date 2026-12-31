goal Numbers "Show how exact numbers are."

module Numbers for Numbers

fn main(terminal: Terminal) {
  terminal.print("{0.1 + 0.2}")
  terminal.print("{Float(0.1) + Float(0.2)}")
  terminal.print("{1 / 3}")
  terminal.print("{2 / 3 * 3}")
  terminal.print("{10 / 4}")
  terminal.print("{7.quotient(2)} {(-7).quotient(2)} {(-7).remainder(2)}")
  terminal.print("{Float(1) / Float(0)}")
  terminal.print("{9_223_372_036_854_775_807}")
}
