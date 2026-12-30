goal WrongPlain "Show a mistake that the checker refuses."

module WrongPlain for WrongPlain

fn main(terminal: Terminal) {
  const found: Option<Int> = 5
  terminal.print("{found else 0}")
}
