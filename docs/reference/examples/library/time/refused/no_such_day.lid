module NoSuchDay "Show a date that no calendar has."

fn main(terminal: system.Terminal) {
  terminal.print(Date(year: 2027, month: 2, day: 30).to_text())
}
