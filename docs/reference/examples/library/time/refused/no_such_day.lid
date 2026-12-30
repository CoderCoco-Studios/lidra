goal NoSuchDay "Show a date that no calendar has."

module NoSuchDay for NoSuchDay

fn main(terminal: Terminal) {
  terminal.print(Date(year: 2027, month: 2, day: 30).to_text())
}
