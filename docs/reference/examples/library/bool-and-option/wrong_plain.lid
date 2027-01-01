module WrongPlain "Show a mistake that the checker refuses."

fn main(terminal: system.Terminal) {
  const found: Option<Int> = 5
  terminal.print("{found else 0}")
}
